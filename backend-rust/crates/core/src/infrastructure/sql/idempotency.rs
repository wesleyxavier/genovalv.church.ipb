use std::rc::Rc;

use async_trait::async_trait;
use chrono::Duration;

use crate::application::ports::{
    ClockPort, DbError, DbPort, IdempotencyOutcome, IdempotencyPort, Stmt,
};
use crate::domain::shared::fmt_utc;

const TTL_DIAS: i64 = 7;
/// Status gravado enquanto o handler executa (design D31).
const EM_ANDAMENTO: i64 = 102;

pub struct SqlIdempotency {
    pub db: Rc<dyn DbPort>,
    pub clock: Rc<dyn ClockPort>,
}

#[async_trait(?Send)]
impl IdempotencyPort for SqlIdempotency {
    async fn claim(
        &self,
        key: &str,
        user_id: &str,
        request_hash: &str,
    ) -> Result<IdempotencyOutcome, DbError> {
        let now = self.clock.now_utc();
        let results = self
            .db
            .batch(vec![
                Stmt::new("DELETE FROM idempotency_keys WHERE idempotency_key = ? AND expires_at <= ?")
                    .bind(key)
                    .bind(fmt_utc(now)),
                Stmt::new(
                    "INSERT INTO idempotency_keys \
                     (idempotency_key, user_id, request_hash, status_code, response_body, expires_at) \
                     VALUES (?, ?, ?, ?, '', ?) ON CONFLICT (idempotency_key) DO NOTHING",
                )
                .bind(key)
                .bind(user_id)
                .bind(request_hash)
                .bind(EM_ANDAMENTO)
                .bind(fmt_utc(now + Duration::days(TTL_DIAS))),
                Stmt::new(
                    "SELECT user_id, request_hash, status_code, response_body FROM idempotency_keys \
                     WHERE idempotency_key = ?",
                )
                .bind(key),
            ])
            .await?;

        if results.get(1).is_some_and(|r| r.rows_affected == 1) {
            return Ok(IdempotencyOutcome::Nova);
        }
        let Some(row) = results.get(2).and_then(|r| r.rows.first()) else {
            return Ok(IdempotencyOutcome::EmAndamento);
        };
        if row.text("user_id")? != user_id || row.text("request_hash")? != request_hash {
            return Ok(IdempotencyOutcome::Reutilizada);
        }
        match row.int("status_code")? {
            EM_ANDAMENTO => Ok(IdempotencyOutcome::EmAndamento),
            status => Ok(IdempotencyOutcome::Repetida {
                status: u16::try_from(status).unwrap_or(500),
                body: row.text("response_body")?,
            }),
        }
    }

    async fn complete(
        &self,
        key: &str,
        user_id: &str,
        status: u16,
        body: &str,
    ) -> Result<(), DbError> {
        let stmt = Stmt::new(
            "UPDATE idempotency_keys SET status_code = ?, response_body = ? \
             WHERE idempotency_key = ? AND user_id = ?",
        )
        .bind(i64::from(status))
        .bind(body)
        .bind(key)
        .bind(user_id);
        self.db.query(stmt).await.map(|_| ())
    }

    async fn release(&self, key: &str, user_id: &str) -> Result<(), DbError> {
        let stmt =
            Stmt::new("DELETE FROM idempotency_keys WHERE idempotency_key = ? AND user_id = ?")
                .bind(key)
                .bind(user_id);
        self.db.query(stmt).await.map(|_| ())
    }
}

use async_trait::async_trait;
use serde_json::{Value, json};

use super::codec::{decode_error, decode_result, encode_stmt};
use crate::application::ports::{DbError, DbPort, HttpTransport, QueryResult, Stmt};

pub struct HranaDb<T: HttpTransport> {
    transport: T,
    url: String,
    token: String,
}

impl<T: HttpTransport> HranaDb<T> {
    /// `url` é a base do banco (`http://sqld:8080` ou `libsql://...`).
    pub fn new(transport: T, url: &str, token: &str) -> Self {
        let url = url.replacen("libsql://", "https://", 1);
        let url = format!("{}/v2/pipeline", url.trim_end_matches('/'));
        Self {
            transport,
            url,
            token: token.to_string(),
        }
    }

    /// Envia o pipeline (com `close`) e devolve os itens de `results`.
    async fn pipeline(&self, mut requests: Vec<Value>) -> Result<Vec<Value>, DbError> {
        requests.push(json!({ "type": "close" }));
        let body = json!({ "baton": null, "requests": requests }).to_string();
        let (status, body) = self
            .transport
            .post_json(&self.url, &self.token, body)
            .await
            .map_err(|_| DbError::Unavailable)?;
        if status != 200 {
            return Err(DbError::Unavailable);
        }
        let mut body: Value = serde_json::from_str(&body).map_err(|_| DbError::Unavailable)?;
        match body["results"].take() {
            Value::Array(results) => Ok(results),
            _ => Err(DbError::Unavailable),
        }
    }

    /// Resultado de um request do pipeline.
    fn response(results: &[Value], index: usize) -> Result<&Value, DbError> {
        let item = results.get(index).ok_or(DbError::Unavailable)?;
        match item["type"].as_str() {
            Some("ok") => Ok(&item["response"]["result"]),
            _ => Err(decode_error(&item["error"])),
        }
    }
}

#[async_trait(?Send)]
impl<T: HttpTransport> DbPort for HranaDb<T> {
    async fn query(&self, stmt: Stmt) -> Result<QueryResult, DbError> {
        let results = self
            .pipeline(vec![
                json!({ "type": "execute", "stmt": encode_stmt(&stmt) }),
            ])
            .await?;
        decode_result(Self::response(&results, 0)?)
    }

    async fn batch(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError> {
        let requests = stmts
            .iter()
            .map(|s| json!({ "type": "execute", "stmt": encode_stmt(s) }))
            .collect();
        let results = self.pipeline(requests).await?;
        (0..stmts.len())
            .map(|i| decode_result(Self::response(&results, i)?))
            .collect()
    }

    async fn transaction(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError> {
        let ok = |step: usize| json!({ "type": "ok", "step": step });
        // Passos: 0 BEGIN, 1..=n statements, n+1 COMMIT, n+2 ROLLBACK se o COMMIT não ocorreu.
        let n = stmts.len();
        let mut steps = vec![json!({ "stmt": { "sql": "BEGIN IMMEDIATE" } })];
        for (i, stmt) in stmts.iter().enumerate() {
            steps.push(json!({ "condition": ok(i), "stmt": encode_stmt(stmt) }));
        }
        steps.push(json!({ "condition": ok(n), "stmt": { "sql": "COMMIT" } }));
        steps.push(json!({
            "condition": { "type": "not", "cond": ok(n + 1) },
            "stmt": { "sql": "ROLLBACK" }
        }));

        let results = self
            .pipeline(vec![
                json!({ "type": "batch", "batch": { "steps": steps } }),
            ])
            .await?;
        let batch = Self::response(&results, 0)?;
        // O erro do ROLLBACK (passo n+2) é consequência e não interessa.
        let erro = batch["step_errors"]
            .as_array()
            .and_then(|errors| errors.iter().take(n + 2).find(|e| !e.is_null()));
        if let Some(erro) = erro {
            return Err(decode_error(erro));
        }
        if batch["step_results"][n + 1].is_null() {
            return Err(DbError::Protocol("transacao sem commit".to_string()));
        }
        (1..=n)
            .map(|i| decode_result(&batch["step_results"][i]))
            .collect()
    }
}

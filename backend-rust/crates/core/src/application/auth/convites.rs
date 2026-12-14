//! Convite de primeiro acesso: token de 32 bytes, só o SHA-256 persiste, 24 h, uso único.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::Duration;
use uuid::Uuid;

use super::sessao::hash_token;
use crate::application::AppState;
use crate::application::ports::MailerPort;
use crate::domain::shared::{AppError, RequestContext, fmt_utc};
use crate::infrastructure::sql::auth as sql;

const CONVITE_HORAS: i64 = 24;

pub struct CriarConviteUseCase<'a> {
    pub state: &'a AppState,
    pub mailer: &'a dyn MailerPort,
}

impl CriarConviteUseCase<'_> {
    pub async fn executar(&self, ctx: &RequestContext, membro_id: Uuid) -> Result<(), AppError> {
        let result = self
            .state
            .db
            .query(sql::membro_ativo(ctx.church_id, membro_id))
            .await?;
        let row = result.rows.first().ok_or_else(AppError::nao_encontrado)?;
        let email = row
            .opt_text("email")?
            .ok_or_else(|| AppError::regra("ERR_MEMBRO_SEM_EMAIL"))?;

        let token = URL_SAFE_NO_PAD.encode(self.state.random.bytes(32));
        let now = self.state.clock.now_utc();
        let expires_at = fmt_utc(now + Duration::hours(CONVITE_HORAS));
        let stmt = sql::criar_convite(
            ctx.church_id,
            &hash_token(&token),
            membro_id,
            &email,
            &expires_at,
            &fmt_utc(now),
        );
        self.state.db.query(stmt).await?;

        self.mailer
            .enviar_convite(&email, &token)
            .await
            .map_err(|_| AppError::regra("ERR_ENVIO_CONVITE"))
    }
}

pub struct AceitarConviteUseCase<'a> {
    pub state: &'a AppState,
}

impl AceitarConviteUseCase<'_> {
    /// Marca o convite como usado em um único statement. Não distingue o motivo da recusa.
    pub async fn executar(&self, token: &str) -> Result<(), AppError> {
        let agora = fmt_utc(self.state.clock.now_utc());
        let stmt = sql::usar_convite(self.state.config.church_id, &hash_token(token), &agora);
        let result = self.state.db.query(stmt).await?;
        if result.rows_affected == 1 {
            Ok(())
        } else {
            Err(AppError::regra("ERR_CONVITE_INVALIDO"))
        }
    }
}

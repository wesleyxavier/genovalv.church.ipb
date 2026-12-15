//! Convite e link de acesso: token de 32 bytes, só o SHA-256 persiste, 24 h, uso único.
//! Aceitar o convite inicia a sessão (spec `acesso`). Não há senha.

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::sessao::{SESSAO_APARELHO_DIAS, SESSAO_MINUTOS, hash_token};
use crate::application::AppState;
use crate::application::ports::MailerPort;
use crate::domain::rbac::Perfil;
use crate::domain::shared::{AppError, Email, RequestContext, fmt_utc};
use crate::infrastructure::sql::auth as sql;

const CONVITE_HORAS: i64 = 24;
/// Intervalo mínimo entre dois links pedidos na tela pública para a mesma pessoa.
const LINK_INTERVALO_MINUTOS: i64 = 5;

fn novo_token(state: &AppState) -> String {
    URL_SAFE_NO_PAD.encode(state.random.bytes(32))
}

fn validade(agora: DateTime<Utc>) -> String {
    fmt_utc(agora + Duration::hours(CONVITE_HORAS))
}

pub struct CriarConviteUseCase<'a> {
    pub state: &'a AppState,
    pub mailer: &'a dyn MailerPort,
}

impl CriarConviteUseCase<'_> {
    /// Devolve o token para o modo de desenvolvimento, sem envio de e-mail.
    /// Somente Admin convida quem tem acesso maior que o de Membro.
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        membro_id: Uuid,
    ) -> Result<String, AppError> {
        let result = self
            .state
            .db
            .query(sql::membro_ativo(ctx.church_id, membro_id))
            .await?;
        let row = result.rows.first().ok_or_else(AppError::nao_encontrado)?;
        if ctx.perfil != Perfil::Admin && row.text("perfil")? != Perfil::Membro.as_str() {
            return Err(AppError::acesso_negado());
        }
        let email = row
            .opt_text("email")?
            .ok_or_else(|| AppError::regra("ERR_MEMBRO_SEM_EMAIL"))?;

        let token = novo_token(self.state);
        let now = self.state.clock.now_utc();
        let stmt = sql::criar_convite(
            ctx.church_id,
            &hash_token(&token),
            membro_id,
            &email,
            &validade(now),
            &fmt_utc(now),
        );
        self.state.db.query(stmt).await?;

        self.mailer
            .enviar_convite(&email, &token)
            .await
            .map_err(|_| AppError::regra("ERR_ENVIO_CONVITE"))?;
        Ok(token)
    }
}

pub struct SolicitarLinkUseCase<'a> {
    pub state: &'a AppState,
    pub mailer: &'a dyn MailerPort,
}

impl SolicitarLinkUseCase<'_> {
    /// Resposta neutra: o resultado não revela se o e-mail está cadastrado.
    pub async fn executar(&self, email: &str) -> Result<(), AppError> {
        let email = Email::parse(email)?;
        let token = novo_token(self.state);
        let now = self.state.clock.now_utc();
        let stmt = sql::criar_link(
            self.state.config.church_id,
            &hash_token(&token),
            email.as_str(),
            &validade(now),
            &fmt_utc(now),
            &fmt_utc(now - Duration::minutes(LINK_INTERVALO_MINUTOS)),
        );
        if self.state.db.query(stmt).await?.rows_affected == 1 {
            // Falha de envio não muda a resposta: ela denunciaria o cadastro.
            let _ = self.mailer.enviar_convite(email.as_str(), &token).await;
        }
        Ok(())
    }
}

/// Sessão iniciada pelo convite.
#[derive(Debug)]
pub struct AcessoIniciado {
    pub usuario_id: String,
    /// Token a gravar no cookie.
    pub token_sessao: String,
}

pub struct AceitarConviteUseCase<'a> {
    pub state: &'a AppState,
}

impl AceitarConviteUseCase<'_> {
    /// Marca o convite como usado e cria a sessão na mesma transação.
    /// Não distingue o motivo da recusa.
    pub async fn executar(&self, token: &str) -> Result<AcessoIniciado, AppError> {
        let now = self.state.clock.now_utc();
        let agora = fmt_utc(now);
        let convite = hash_token(token);
        let church_id = self.state.config.church_id;
        let token_sessao = novo_token(self.state);
        let results = self
            .state
            .db
            .transaction(vec![
                sql::usar_convite(church_id, &convite, &agora),
                sql::criar_sessao_do_convite(sql::SessaoDoConvite {
                    id: &hash_token(&token_sessao),
                    church_id,
                    token_hash: &convite,
                    chave_nova: &STANDARD.encode(self.state.random.bytes(32)),
                    device_expires_at: &fmt_utc(now + Duration::days(SESSAO_APARELHO_DIAS)),
                    expires_at: &fmt_utc(now + Duration::minutes(SESSAO_MINUTOS)),
                    agora: &agora,
                }),
                sql::dono_do_convite(church_id, &convite),
                sql::registrar_entrada_por_convite(
                    self.state.ids.uuid_v7(),
                    church_id,
                    &convite,
                    &agora,
                ),
            ])
            .await?;
        let usado = results.first().is_some_and(|r| r.rows_affected == 1);
        match results.get(2).and_then(|r| r.rows.first()) {
            Some(row) if usado => Ok(AcessoIniciado {
                usuario_id: row.text("membro_id")?,
                token_sessao,
            }),
            _ => Err(AppError::regra("ERR_CONVITE_INVALIDO")),
        }
    }
}

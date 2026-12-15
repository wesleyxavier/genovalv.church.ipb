use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use chrono::Duration;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::application::AppState;
use crate::domain::rbac::{Perfil, Permissao, PermissaoPolicy};
use crate::domain::shared::{AppError, RequestContext, fmt_utc};
use crate::infrastructure::sql::auditoria::{AcaoAuditada, registrar};
use crate::infrastructure::sql::auth as sql;

pub const SESSAO_MINUTOS: i64 = 30;
pub const SESSAO_APARELHO_DIAS: i64 = 7;

/// O banco guarda somente o SHA-256 (hex) de tokens de sessão e de convite.
pub fn hash_token(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Debug, Serialize)]
pub struct UsuarioAtual {
    pub id: uuid::Uuid,
    pub nome_exibicao: String,
}

#[derive(Debug, Serialize)]
pub struct SessaoAtual {
    pub usuario: UsuarioAtual,
    pub perfil: Perfil,
    pub permissoes: Vec<Permissao>,
    pub indexeddb_key_b64: String,
    pub expires_at: String,
    pub device_expires_at: String,
    /// Token a gravar no cookie quando uma sessão nova foi criada.
    #[serde(skip)]
    pub novo_token: Option<String>,
}

pub struct ObterSessaoAtualUseCase<'a> {
    pub state: &'a AppState,
}

impl ObterSessaoAtualUseCase<'_> {
    /// Reutiliza a sessão do cookie ou cria uma linha em `sessoes` (design D7 e D8).
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        token: Option<&str>,
    ) -> Result<SessaoAtual, AppError> {
        let now = self.state.clock.now_utc();
        let agora = fmt_utc(now);
        let anterior = token.map(hash_token).unwrap_or_default();

        if token.is_some() {
            let stmt = sql::sessao_do_usuario(ctx.church_id, ctx.user_id, &anterior, &agora);
            let result = self.state.db.query(stmt).await?;
            if let Some(row) = result.rows.first() {
                return Ok(SessaoAtual {
                    usuario: UsuarioAtual {
                        id: ctx.user_id,
                        nome_exibicao: row.text("nome_exibicao")?,
                    },
                    perfil: ctx.perfil,
                    permissoes: PermissaoPolicy::permissoes(ctx.perfil),
                    indexeddb_key_b64: row.text("indexeddb_key_b64")?,
                    expires_at: row.text("expires_at")?,
                    device_expires_at: row.text("device_expires_at")?,
                    novo_token: None,
                });
            }
        }

        let novo_token = URL_SAFE_NO_PAD.encode(self.state.random.bytes(32));
        let id = hash_token(&novo_token);
        let chave = STANDARD.encode(self.state.random.bytes(32));
        let expires_at = fmt_utc(now + Duration::minutes(SESSAO_MINUTOS));
        let device_expires_at = fmt_utc(now + Duration::days(SESSAO_APARELHO_DIAS));

        // Copia a chave antes de limpar as sessões expiradas, na mesma transação.
        let results = self
            .state
            .db
            .transaction(vec![
                sql::criar_sessao(sql::NovaSessao {
                    id: &id,
                    church_id: ctx.church_id,
                    user_id: ctx.user_id,
                    chave_nova: &chave,
                    sessao_anterior: &anterior,
                    device_expires_at: &device_expires_at,
                    expires_at: &expires_at,
                    agora: &agora,
                }),
                sql::limpar_sessoes_expiradas(ctx.church_id, ctx.user_id, &agora),
                sql::sessao_do_usuario(ctx.church_id, ctx.user_id, &id, &agora),
                registrar(AcaoAuditada {
                    id: self.state.ids.uuid_v7(),
                    church_id: ctx.church_id,
                    ator: ctx.user_id,
                    acao: "acesso.entrar",
                    entidade: "membro",
                    entidade_id: ctx.user_id,
                    em: &agora,
                }),
            ])
            .await?;
        let row = results
            .get(2)
            .and_then(|r| r.rows.first())
            .ok_or_else(AppError::interno)?;

        Ok(SessaoAtual {
            usuario: UsuarioAtual {
                id: ctx.user_id,
                nome_exibicao: row.text("nome_exibicao")?,
            },
            perfil: ctx.perfil,
            permissoes: PermissaoPolicy::permissoes(ctx.perfil),
            indexeddb_key_b64: row.text("indexeddb_key_b64")?,
            expires_at,
            device_expires_at,
            novo_token: Some(novo_token),
        })
    }
}

pub struct LogoutUseCase<'a> {
    pub state: &'a AppState,
}

impl LogoutUseCase<'_> {
    /// Apaga a sessão do cookie, o que revoga o acesso e a chave offline.
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        token: Option<&str>,
    ) -> Result<(), AppError> {
        if let Some(token) = token {
            let stmt = sql::apagar_sessao(ctx.church_id, ctx.user_id, &hash_token(token));
            self.state.db.query(stmt).await?;
        }
        Ok(())
    }
}

pub struct EncerrarSessoesUseCase<'a> {
    pub state: &'a AppState,
}

impl EncerrarSessoesUseCase<'_> {
    /// Apaga todas as sessões da própria pessoa, em qualquer aparelho.
    pub async fn executar(&self, ctx: &RequestContext) -> Result<(), AppError> {
        let em = fmt_utc(self.state.clock.now_utc());
        let auditoria = registrar(AcaoAuditada {
            id: self.state.ids.uuid_v7(),
            church_id: ctx.church_id,
            ator: ctx.user_id,
            acao: "sessoes.encerrar",
            entidade: "membro",
            entidade_id: ctx.user_id,
            em: &em,
        });
        self.state
            .db
            .transaction(vec![
                sql::apagar_sessoes(ctx.church_id, ctx.user_id),
                auditoria,
            ])
            .await?;
        Ok(())
    }
}

//! `DevAuthGuard` e `SessionAuthGuard`: os únicos criadores de `RequestContext`.

use chrono::{Duration, SecondsFormat};
use uuid::Uuid;

use super::sessao::{SESSAO_MINUTOS, hash_token};
use crate::application::{AppState, DevAuthConfig};
use crate::domain::rbac::Perfil;
use crate::domain::shared::{AppError, RequestContext, fmt_utc, parse_utc};
use crate::infrastructure::sql::auth as sql;

/// Intervalo mínimo entre renovações, para não escrever a cada requisição.
const RENOVACAO_MINIMA_SEGUNDOS: i64 = 60;

/// O que a requisição apresentou.
#[derive(Debug, Default, Clone)]
pub struct Credenciais {
    pub dev_user_id: Option<String>,
    pub dev_perfil: Option<String>,
    pub session_token: Option<String>,
}

pub async fn autenticar(
    state: &AppState,
    cred: &Credenciais,
    trace_id: &str,
) -> Result<RequestContext, AppError> {
    if let Some(dev) = &state.config.dev_auth
        && (cred.dev_user_id.is_some() || dev.user_id.is_some())
    {
        return dev_auth(state, dev, cred, trace_id).await;
    }
    session_auth(state, cred, trace_id).await
}

/// Precedência (design D7): headers; perfil do banco quando só o usuário é informado; env.
async fn dev_auth(
    state: &AppState,
    dev: &DevAuthConfig,
    cred: &Credenciais,
    trace_id: &str,
) -> Result<RequestContext, AppError> {
    let user_id = cred.dev_user_id.as_ref().or(dev.user_id.as_ref());
    let user_id = user_id
        .and_then(|v| Uuid::try_parse(v).ok())
        .ok_or_else(AppError::nao_autenticado)?;
    let church_id = state.config.church_id;

    let result = state
        .db
        .query(sql::membro_ativo(church_id, user_id))
        .await?;
    let row = result.rows.first().ok_or_else(AppError::nao_autenticado)?;

    let perfil = match (&cred.dev_perfil, &cred.dev_user_id, &dev.perfil) {
        (Some(header), _, _) => header.clone(),
        (None, None, Some(env)) => env.clone(),
        _ => row.text("perfil")?,
    };
    let perfil = Perfil::parse(&perfil).ok_or_else(AppError::nao_autenticado)?;

    Ok(RequestContext {
        church_id,
        user_id,
        perfil,
        trace_id: trace_id.to_string(),
    })
}

/// Valida o cookie e desliza a expiração até o limite do aparelho (design D9).
async fn session_auth(
    state: &AppState,
    cred: &Credenciais,
    trace_id: &str,
) -> Result<RequestContext, AppError> {
    let token = cred
        .session_token
        .as_ref()
        .ok_or_else(AppError::nao_autenticado)?;
    let church_id = state.config.church_id;
    let id = hash_token(token);
    let now = state.clock.now_utc();

    let result = state
        .db
        .query(sql::sessao_valida(church_id, &id, &fmt_utc(now)))
        .await?;
    let row = result.rows.first().ok_or_else(AppError::nao_autenticado)?;

    let user_id = Uuid::try_parse(&row.text("user_id")?).map_err(|_| AppError::interno())?;
    let perfil = Perfil::parse(&row.text("perfil")?).ok_or_else(AppError::nao_autenticado)?;

    let atual = parse_utc(&row.text("expires_at")?).ok_or_else(AppError::interno)?;
    let limite = parse_utc(&row.text("device_expires_at")?).ok_or_else(AppError::interno)?;
    let nova = (now + Duration::minutes(SESSAO_MINUTOS)).min(limite);
    if (nova - atual).num_seconds() > RENOVACAO_MINIMA_SEGUNDOS {
        let nova = nova.to_rfc3339_opts(SecondsFormat::Secs, true);
        state
            .db
            .query(sql::renovar_sessao(church_id, &id, &nova))
            .await?;
    }

    Ok(RequestContext {
        church_id,
        user_id,
        perfil,
        trace_id: trace_id.to_string(),
    })
}

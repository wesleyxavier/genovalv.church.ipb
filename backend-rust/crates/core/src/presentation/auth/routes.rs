use serde_json::json;
use uuid::Uuid;

use super::dto::{AceitarConviteDto, CriarConviteDto, UsuarioDev};
use crate::application::auth::{
    AceitarConviteUseCase, CriarConviteUseCase, LogoutUseCase, ObterSessaoAtualUseCase,
    SESSAO_APARELHO_DIAS,
};
use crate::domain::rbac::Acao;
use crate::domain::shared::AppError;
use crate::infrastructure::sql::auth as sql;
use crate::presentation::http::{HttpResponse, Method, SESSION_COOKIE};
use crate::presentation::router::{HandlerFuture, HandlerInput, Idem, PublicInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/auth/me", Acao::Sessao, me);
    r.post("/api/auth/logout", Acao::Sessao, logout)
        .idempotency(Idem::None);
    r.post("/api/auth/convites", Acao::ConviteCriar, criar_convite);
    r.public(Method::Post, "/api/auth/convites/aceitar", aceitar_convite);
}

/// Somente em builds com `dev-auth`.
pub fn register_dev(r: &mut Router) {
    r.public(Method::Get, "/api/auth/dev-usuarios", dev_usuarios);
}

fn cookie(token: &str, max_age: i64) -> String {
    format!(
        "{SESSION_COOKIE}={token}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age={max_age}"
    )
}

fn me(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let use_case = ObterSessaoAtualUseCase { state: i.state };
        let sessao = use_case
            .executar(i.ctx, i.req.cookie(SESSION_COOKIE))
            .await?;
        let mut response = HttpResponse::json(200, &sessao);
        if let Some(token) = &sessao.novo_token {
            let max_age = SESSAO_APARELHO_DIAS * 24 * 60 * 60;
            response = response.header_value("set-cookie", &cookie(token, max_age));
        }
        Ok(response)
    })
}

fn logout(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        LogoutUseCase { state: i.state }
            .executar(i.ctx, i.req.cookie(SESSION_COOKIE))
            .await?;
        Ok(HttpResponse::no_content().header_value("set-cookie", &cookie("", 0)))
    })
}

fn criar_convite(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let mailer = i
            .state
            .mailer
            .as_deref()
            .ok_or_else(AppError::funcionalidade_desabilitada)?;
        let dto: CriarConviteDto = i.req.parse_json()?;
        let membro_id = Uuid::try_parse(&dto.membro_id).map_err(|_| AppError::nao_encontrado())?;
        CriarConviteUseCase {
            state: i.state,
            mailer,
        }
        .executar(i.ctx, membro_id)
        .await?;
        Ok(HttpResponse::created(membro_id))
    })
}

fn aceitar_convite(i: PublicInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        if i.state.mailer.is_none() {
            return Err(AppError::funcionalidade_desabilitada());
        }
        let dto: AceitarConviteDto = i.req.parse_json()?;
        AceitarConviteUseCase { state: i.state }
            .executar(&dto.token)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn dev_usuarios(i: PublicInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let result = i
            .state
            .db
            .query(sql::usuarios_dev(i.state.config.church_id))
            .await?;
        let mut items = Vec::with_capacity(result.rows.len());
        for row in &result.rows {
            items.push(UsuarioDev {
                id: row.text("id")?,
                nome_exibicao: row.text("nome_exibicao")?,
                perfil: row.text("perfil")?,
            });
        }
        Ok(HttpResponse::json(200, &json!({ "items": items })))
    })
}

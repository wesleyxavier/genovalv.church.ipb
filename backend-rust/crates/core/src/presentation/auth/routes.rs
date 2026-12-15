use serde_json::json;
use uuid::Uuid;

use super::dto::{AceitarConviteDto, CriarConviteDto, SolicitarLinkDto, UsuarioDev};
use crate::application::auth::{
    AceitarConviteUseCase, CriarConviteUseCase, EncerrarSessoesUseCase, LogoutUseCase,
    ObterSessaoAtualUseCase, SESSAO_APARELHO_DIAS, SolicitarLinkUseCase,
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
    r.post("/api/auth/sessoes/encerrar", Acao::Sessao, encerrar_sessoes)
        .idempotency(Idem::None);
    // Sem idempotência: em desenvolvimento a resposta leva o token, que não pode ser gravado.
    r.post("/api/auth/convites", Acao::ConviteCriar, criar_convite)
        .idempotency(Idem::None)
        .audita("acesso.convidar", "membro");
    r.public(Method::Post, "/api/auth/convites/aceitar", aceitar_convite);
    r.public(Method::Post, "/api/auth/link", solicitar_link);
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

fn encerrar_sessoes(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        EncerrarSessoesUseCase { state: i.state }
            .executar(i.ctx)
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
        let token = CriarConviteUseCase {
            state: i.state,
            mailer,
        }
        .executar(i.ctx, membro_id)
        .await?;
        // Sem e-mail real em desenvolvimento: a tela mostra o link simulado.
        if i.state.config.dev_auth.is_some() {
            let link = format!("/ativar#token={token}");
            return Ok(HttpResponse::json(
                201,
                &json!({ "id": membro_id, "link_simulado": link }),
            ));
        }
        Ok(HttpResponse::created(membro_id))
    })
}

fn aceitar_convite(i: PublicInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        if i.state.mailer.is_none() {
            return Err(AppError::funcionalidade_desabilitada());
        }
        let dto: AceitarConviteDto = i.req.parse_json()?;
        let acesso = AceitarConviteUseCase { state: i.state }
            .executar(&dto.token)
            .await?;
        let max_age = SESSAO_APARELHO_DIAS * 24 * 60 * 60;
        Ok(
            HttpResponse::json(200, &json!({ "usuario_id": acesso.usuario_id }))
                .header_value("set-cookie", &cookie(&acesso.token_sessao, max_age)),
        )
    })
}

fn solicitar_link(i: PublicInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let mailer = i
            .state
            .mailer
            .as_deref()
            .ok_or_else(AppError::funcionalidade_desabilitada)?;
        let dto: SolicitarLinkDto = i.req.parse_json()?;
        SolicitarLinkUseCase {
            state: i.state,
            mailer,
        }
        .executar(&dto.email)
        .await?;
        Ok(HttpResponse::json(202, &json!({})))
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

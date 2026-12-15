//! Pipeline: trava `dev-auth`/`APP_ENV`, `trace_id`, match, auth, Origin e
//! `Content-Type`, payload, RBAC, idempotência, handler, cabeçalhos e log.

use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::http::{HttpRequest, HttpResponse, SESSION_COOKIE};
use super::router::{Access, HandlerInput, Idem, PublicInput, Route, Router};
use super::{
    administracao, auth, celulas, comunicados, ebd, escalas, eventos, financeiro, health,
    importacao, local_storage, membros, painel, perfil,
};
use crate::application::AppState;
use crate::application::auth::{Credenciais, autenticar};
use crate::application::ports::{IdempotencyOutcome, LogEvent, LogLevel};
use crate::domain::rbac::{Escopo, PermissaoPolicy};
use crate::domain::shared::{AppError, RequestContext, fmt_utc};
use crate::infrastructure::sql::auditoria::{AcaoAuditada, registrar};

const MAX_IDEMPOTENT_BODY: usize = 65_536;

/// Tabela de rotas. Cada módulo registra as suas em `presentation/<modulo>/routes.rs`.
pub fn rotas(state: &AppState) -> Router {
    let mut r = Router::default();
    health::register(&mut r);
    auth::routes::register(&mut r);
    if state.config.dev_auth.is_some() {
        auth::routes::register_dev(&mut r);
    }
    if state.local_storage.is_some() && state.config.app_env == "dev" {
        local_storage::register(&mut r);
    }
    membros::routes::register(&mut r);
    perfil::routes::register(&mut r);
    comunicados::routes::register(&mut r);
    eventos::routes::register(&mut r);
    ebd::routes::register(&mut r);
    escalas::routes::register(&mut r);
    celulas::routes::register(&mut r);
    financeiro::routes::register(&mut r);
    importacao::routes::register(&mut r);
    painel::routes::register(&mut r);
    administracao::routes::register(&mut r);
    r
}

/// Informações do atendimento que vão para o log.
struct Atendimento {
    route_pattern: &'static str,
    user_id: Option<Uuid>,
}

pub struct App {
    pub state: AppState,
    pub router: Router,
}

impl App {
    pub fn new(state: AppState) -> Self {
        let router = rotas(&state);
        Self { state, router }
    }

    pub async fn handle(&self, req: HttpRequest) -> HttpResponse {
        let inicio = self.state.clock.now_utc();
        let trace_id = self.state.ids.uuid_v7().to_string();
        let mut atendimento = Atendimento {
            route_pattern: "unmatched",
            user_id: None,
        };

        let result = self.atender(req, &trace_id, &mut atendimento).await;
        let (response, code) = match result {
            Ok(response) => (response, None),
            Err(e) => (
                HttpResponse::json(e.status, &e.to_body(&trace_id)),
                Some(e.code),
            ),
        };
        let response = security_headers(response);

        let level = match response.status {
            500.. => LogLevel::Error,
            400.. => LogLevel::Warn,
            _ => LogLevel::Info,
        };
        self.state.logger.log(&LogEvent {
            level,
            trace_id,
            user_id: atendimento.user_id,
            code,
            route_pattern: atendimento.route_pattern,
            status: response.status,
            duration_ms: (self.state.clock.now_utc() - inicio).num_milliseconds(),
        });
        response
    }

    async fn atender(
        &self,
        mut req: HttpRequest,
        trace_id: &str,
        atendimento: &mut Atendimento,
    ) -> Result<HttpResponse, AppError> {
        let config = &self.state.config;
        // Trava de segurança: build com dev-auth só atende em APP_ENV=dev (PRD §4.1).
        if config.dev_auth.is_some() && config.app_env != "dev" {
            return Err(AppError::interno());
        }

        let (route, params) = self
            .router
            .find(req.method, &req.path)
            .ok_or_else(AppError::nao_encontrado)?;
        atendimento.route_pattern = route.pattern;
        req.params = params;

        match route.access {
            Access::Publico(handler) => {
                verificar_requisicao(route, &req)?;
                handler(PublicInput {
                    state: &self.state,
                    req: &req,
                })
                .await
            }
            Access::Protegido(acao, handler) => {
                let cred = Credenciais {
                    dev_user_id: req.header("x-dev-user-id").map(str::to_string),
                    dev_perfil: req.header("x-dev-profile").map(str::to_string),
                    session_token: req.cookie(SESSION_COOKIE).map(str::to_string),
                };
                let ctx = autenticar(&self.state, &cred, trace_id).await?;
                atendimento.user_id = Some(ctx.user_id);
                verificar_requisicao(route, &req)?;

                let escopo = PermissaoPolicy::escopo(ctx.perfil, acao);
                if escopo == Escopo::Negado {
                    return Err(AppError::acesso_negado());
                }
                let input = HandlerInput {
                    state: &self.state,
                    ctx: &ctx,
                    escopo,
                    req: &req,
                };
                let chave = chave_idempotencia(route, &req)?;
                // O histórico fica dentro do `future`: resposta repetida não registra de novo.
                let atendido = Box::pin(self.auditado(route, &ctx, &req, handler(input), trace_id));
                match chave {
                    None => atendido.await,
                    Some(key) => self.idempotente(&key, &ctx, &req, atendido, trace_id).await,
                }
            }
        }
    }

    /// Grava o histórico das rotas marcadas com `audita`, somente depois do sucesso: a recusa
    /// sai pelo `?`.
    /// A operação já foi confirmada: falha ao registrar vai para o log e não muda a resposta.
    async fn auditado(
        &self,
        route: &Route,
        ctx: &RequestContext,
        req: &HttpRequest,
        handler: super::router::HandlerFuture<'_>,
        trace_id: &str,
    ) -> Result<HttpResponse, AppError> {
        let response = handler.await?;
        let Some((acao, entidade)) = route.auditoria else {
            return Ok(response);
        };
        // Só identificadores: `{id}` da rota, o criado na resposta ou a própria igreja.
        let corpo = response.body_json();
        let entidade_id = ["id", "membro_id"]
            .iter()
            .find_map(|p| req.params.get(*p).map(String::as_str))
            .or_else(|| corpo["id"].as_str())
            .and_then(|v| Uuid::try_parse(v).ok())
            .unwrap_or(ctx.church_id);
        let em = fmt_utc(self.state.clock.now_utc());
        let registro = registrar(AcaoAuditada {
            id: self.state.ids.uuid_v7(),
            church_id: ctx.church_id,
            ator: ctx.user_id,
            acao,
            entidade,
            entidade_id,
            em: &em,
        });
        if self.state.db.query(registro).await.is_err() {
            self.state.logger.log(&LogEvent {
                level: LogLevel::Error,
                trace_id: trace_id.to_string(),
                user_id: Some(ctx.user_id),
                code: Some("ERR_AUDITORIA"),
                route_pattern: route.pattern,
                status: response.status,
                duration_ms: 0,
            });
        }
        Ok(response)
    }

    /// Reserva a chave antes do handler; o `future` só executa se a chave for nova.
    async fn idempotente(
        &self,
        key: &str,
        ctx: &RequestContext,
        req: &HttpRequest,
        handler: super::router::HandlerFuture<'_>,
        trace_id: &str,
    ) -> Result<HttpResponse, AppError> {
        let user_id = ctx.user_id.to_string();
        let mut hasher = Sha256::new();
        hasher.update(format!("{}\n{}\n", req.method.as_str(), req.path));
        hasher.update(&req.body);
        let hash: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();

        let port = &self.state.idempotency;
        match port.claim(key, &user_id, &hash).await? {
            IdempotencyOutcome::Nova => {}
            IdempotencyOutcome::Reutilizada => {
                return Err(AppError::regra("ERR_IDEMPOTENCY_KEY_REUSADA"));
            }
            IdempotencyOutcome::EmAndamento => {
                return Err(AppError::conflito("ERR_IDEMPOTENCY_EM_ANDAMENTO"));
            }
            IdempotencyOutcome::Repetida { status, body } => {
                let mut response = HttpResponse::empty(status);
                if !body.is_empty() {
                    response = response.header_value("content-type", "application/json");
                    response.body = body.into_bytes();
                }
                return Ok(response);
            }
        }

        // Erros 4xx são salvos como resposta; 5xx libera a chave para nova tentativa.
        let response = match handler.await {
            Ok(response) => response,
            Err(e) => HttpResponse::json(e.status, &e.to_body(trace_id)),
        };
        let body = String::from_utf8_lossy(&response.body);
        if response.status >= 500 || body.len() > MAX_IDEMPOTENT_BODY {
            port.release(key, &user_id).await?;
        } else {
            port.complete(key, &user_id, response.status, &body).await?;
        }
        Ok(response)
    }
}

/// Mutações: `Origin`, quando presente, deve ser o host da aplicação; corpo deve ser JSON.
/// Depois, o limite de payload da rota.
fn verificar_requisicao(route: &Route, req: &HttpRequest) -> Result<(), AppError> {
    if req.method.is_mutation() {
        verificar_origem_e_tipo(route, req)?;
    }
    if req.body.len() > route.max_body {
        return Err(AppError::payload_grande());
    }
    Ok(())
}

fn verificar_origem_e_tipo(route: &Route, req: &HttpRequest) -> Result<(), AppError> {
    if let Some(origin) = req.header("origin") {
        let host = origin.split_once("://").map(|(_, host)| host);
        if host.is_none() || host != req.header("host") {
            return Err(AppError::acesso_negado());
        }
    }
    let json = req
        .header("content-type")
        .is_some_and(|v| v.starts_with("application/json"));
    if !route.raw_body && !req.body.is_empty() && !json {
        return Err(AppError::json_invalido());
    }
    Ok(())
}

fn chave_idempotencia(route: &Route, req: &HttpRequest) -> Result<Option<String>, AppError> {
    if route.idem == Idem::None {
        return Ok(None);
    }
    let invalida = || AppError::regra("ERR_IDEMPOTENCY_KEY_INVALIDA");
    match req.header("idempotency-key") {
        None if route.idem == Idem::Required => Err(invalida()),
        None => Ok(None),
        Some(key) if key.len() == 36 && Uuid::try_parse(key).is_ok() => Ok(Some(key.to_string())),
        Some(_) => Err(invalida()),
    }
}

/// Cabeçalhos das respostas da API; os dos assets ficam em `public/_headers`.
fn security_headers(response: HttpResponse) -> HttpResponse {
    response
        .header_value(
            "content-security-policy",
            "default-src 'none'; frame-ancestors 'none'",
        )
        .header_value("x-content-type-options", "nosniff")
        .header_value("x-frame-options", "DENY")
        .header_value("referrer-policy", "no-referrer")
        .header_value("cache-control", "no-store")
}

//! Adaptador Cloudflare Workers: composition root, `fetch` e `scheduled`.
//! A lógica vive em `genova_core`; este crate só converte tipos e implementa ports.
#![cfg(target_arch = "wasm32")]

mod runtime;
mod storage;
mod telemetry;
mod transport;

use std::rc::Rc;

use genova_core::application::ids::UuidV7Gen;
use genova_core::application::ports::{ClockPort, DbPort, FileStoragePort, MailerPort, RandomPort};
use genova_core::application::{AppConfig, AppState, DevAuthConfig, rotina};
use genova_core::domain::shared::DEFAULT_CHURCH_ID;
use genova_core::infrastructure::hrana::HranaDb;
use genova_core::infrastructure::mailer::SimulatedMailer;
use genova_core::infrastructure::sql::SqlIdempotency;
use genova_core::infrastructure::storage::LocalDiskStorageAdapter;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use worker::{Context, Env, Headers, Request, Response, ScheduleContext, ScheduledEvent, event};

/// Corpo máximo lido do runtime; os limites por rota são aplicados no core.
const MAX_LEITURA_BYTES: usize = 6 * 1024 * 1024;

fn var(env: &Env, nome: &str) -> Option<String> {
    let valor = env
        .var(nome)
        .map(|v| v.to_string())
        .or_else(|_| env.secret(nome).map(|v| v.to_string()));
    valor.ok().filter(|v| !v.is_empty())
}

/// Só existe configuração de dev quando a feature está compilada.
fn dev_auth(env: &Env) -> Option<DevAuthConfig> {
    cfg!(feature = "dev-auth").then(|| DevAuthConfig {
        user_id: var(env, "DEV_AUTH_USER_ID"),
        perfil: var(env, "DEV_AUTH_PROFILE"),
    })
}

fn montar_estado(env: &Env) -> worker::Result<AppState> {
    let config = AppConfig {
        // Ausência de APP_ENV nunca é tratada como dev.
        app_env: var(env, "APP_ENV").unwrap_or_else(|| "prod".to_string()),
        church_id: DEFAULT_CHURCH_ID,
        dev_auth: dev_auth(env),
    };
    let url = var(env, "TURSO_URL").ok_or("TURSO_URL ausente")?;
    let token = var(env, "TURSO_AUTH_TOKEN").unwrap_or_default();

    let clock: Rc<dyn ClockPort> = Rc::new(runtime::WorkerClock);
    let random: Rc<dyn RandomPort> = Rc::new(runtime::WorkerRandom);
    let db: Rc<dyn DbPort> = Rc::new(HranaDb::new(transport::FetchTransport, &url, &token));

    // Sem segredo configurado, o segredo é efêmero: URLs assinadas deixam de valer.
    let secret =
        var(env, "STORAGE_SIGNING_SECRET").map_or_else(|| random.bytes(32), String::into_bytes);
    let local = Rc::new(LocalDiskStorageAdapter {
        store: Rc::new(storage::R2ObjectStore::new(env.bucket("STORAGE")?)),
        clock: clock.clone(),
        secret,
    });
    let (storage, local_storage) = escolher_storage(local);
    // Fase 7: SMTP sob `prod-cloud`. Com `dev-auth`, o envio é simulado.
    let mailer: Option<Rc<dyn MailerPort>> =
        cfg!(feature = "dev-auth").then(|| Rc::new(SimulatedMailer) as Rc<dyn MailerPort>);

    Ok(AppState {
        config,
        db: db.clone(),
        clock: clock.clone(),
        ids: Rc::new(UuidV7Gen {
            clock: clock.clone(),
            random: random.clone(),
        }),
        random,
        logger: Rc::new(telemetry::WorkersLogsLogger),
        idempotency: Rc::new(SqlIdempotency { db, clock }),
        storage,
        local_storage,
        mailer,
    })
}

type Storage = (Rc<dyn FileStoragePort>, Option<Rc<LocalDiskStorageAdapter>>);

#[cfg(not(feature = "prod-cloud"))]
fn escolher_storage(local: Rc<LocalDiskStorageAdapter>) -> Storage {
    (local.clone(), Some(local))
}

#[cfg(feature = "prod-cloud")]
fn escolher_storage(_local: Rc<LocalDiskStorageAdapter>) -> Storage {
    (Rc::new(storage::R2PresignedAdapter), None)
}

async fn converter_request(req: &mut Request) -> worker::Result<HttpRequest> {
    let url = req.url()?;
    let method = Method::parse(req.method().as_ref());
    let mut out = HttpRequest::new(method, url.path());
    out.query = url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    out.headers = req
        .headers()
        .entries()
        .map(|(k, v)| (k.to_lowercase(), v))
        .collect();
    if method.is_mutation() {
        let declarado = out
            .header("content-length")
            .and_then(|v| v.parse::<usize>().ok());
        if declarado.is_some_and(|n| n > MAX_LEITURA_BYTES) {
            // Não lê o corpo; um byte além do limite basta para o core responder 413.
            out.body = vec![0; MAX_LEITURA_BYTES];
        } else {
            out.body = req.bytes().await?;
        }
    }
    Ok(out)
}

fn converter_response(res: HttpResponse) -> worker::Result<Response> {
    let headers = Headers::new();
    for (nome, valor) in &res.headers {
        headers.append(nome, valor)?;
    }
    let base = if res.body.is_empty() {
        Response::empty()?
    } else {
        Response::from_bytes(res.body)?
    };
    Ok(base.with_status(res.status).with_headers(headers))
}

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> worker::Result<Response> {
    let app = App::new(montar_estado(&env)?);
    let request = converter_request(&mut req).await?;
    converter_response(app.handle(request).await)
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    match montar_estado(&env) {
        Ok(state) => telemetry::rotina(rotina::executar(&state).await),
        Err(_) => telemetry::rotina(Err(genova_core::domain::shared::AppError::interno())),
    }
}

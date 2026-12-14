//! Router, middlewares, idempotência, cabeçalhos, log e formato HTTP.

use std::cell::Cell;

use futures_executor::block_on;
use genova_core::application::ports::{DbError, Row};
use genova_core::domain::rbac::{Acao, Escopo};
use genova_core::domain::shared::AppError;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::presentation::router::{HandlerFuture, HandlerInput, Idem, Router};
use genova_core::presentation::{App, rotas};
use genova_core::testing::{Fakes, affected, fakes, row, rows};

const ADMIN: &str = "01930000-0000-7000-8000-000000000002";
const CHAVE: &str = "01930000-0000-7000-8000-00000000000a";

thread_local! {
    static EXECUCOES: Cell<u32> = const { Cell::new(0) };
}

fn eco(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        EXECUCOES.with(|c| c.set(c.get() + 1));
        let status = i
            .req
            .query
            .get("status")
            .and_then(|s| s.parse().ok())
            .unwrap_or(201);
        match status {
            422 => Err(AppError::regra("ERR_REGRA")),
            503 => Err(AppError::banco_indisponivel()),
            204 => Ok(HttpResponse::no_content()),
            _ => Ok(HttpResponse::created(
                i.req.params.get("id").cloned().unwrap_or_default(),
            )),
        }
    })
}

fn app(f: &Fakes) -> App {
    let mut app = App::new(f.state.clone());
    app.router.post("/api/teste", Acao::MembroEditar, eco);
    app.router
        .post("/api/teste/obrigatoria", Acao::MembroEditar, eco)
        .idempotency(Idem::Required);
    app.router.get("/api/teste/{id}", Acao::MembroListar, eco);
    app.router.put("/api/teste/{id}", Acao::MembroEditar, eco);
    app.router
        .delete("/api/teste/{id}", Acao::MembroEditar, eco);
    app
}

/// Enfileira o usuário que o dev-auth vai encontrar.
fn como(f: &Fakes, perfil: &str) {
    f.db.push_rows(vec![row(&[("perfil", perfil.into())])]);
}

fn post(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Post, path).header_value("x-dev-user-id", ADMIN)
}

fn enviar(app: &App, req: HttpRequest) -> HttpResponse {
    block_on(app.handle(req))
}

fn execucoes() -> u32 {
    EXECUCOES.with(Cell::get)
}

#[test]
fn health_cabecalhos_e_log() {
    let f = fakes();
    let res = enviar(
        &App::new(f.state.clone()),
        HttpRequest::new(Method::Get, "/api/health"),
    );
    assert_eq!(res.status, 200);
    assert_eq!(res.body_json()["status"], "ok");
    assert_eq!(res.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(res.header("x-frame-options"), Some("DENY"));
    assert_eq!(res.header("cache-control"), Some("no-store"));
    let csp = res.header("content-security-policy").expect("csp");
    assert!(csp.contains("frame-ancestors 'none'") && !csp.contains("unsafe-eval"));

    let log = f.logger.0.borrow()[0].clone();
    assert_eq!(
        (log.route_pattern, log.status, log.code, log.user_id),
        ("/api/health", 200, None, None)
    );

    f.db.push_err(DbError::Unavailable);
    let res = enviar(
        &App::new(f.state.clone()),
        HttpRequest::new(Method::Get, "/api/health"),
    );
    assert_eq!(res.status, 503);
    assert_eq!(res.body_json()["code"], "ERR_BANCO_INDISPONIVEL");
    assert_eq!(f.logger.0.borrow()[1].code, Some("ERR_BANCO_INDISPONIVEL"));
}

#[test]
fn rota_desconhecida() {
    let f = fakes();
    let res = enviar(&app(&f), HttpRequest::new(Method::Get, "/api/nada"));
    assert_eq!(res.status, 404);
    assert!(
        res.body_json()["trace_id"]
            .as_str()
            .is_some_and(|t| t.len() == 36)
    );
    assert_eq!(f.logger.0.borrow()[0].route_pattern, "unmatched");
}

#[test]
fn autenticacao_rbac_e_params() {
    let f = fakes();
    let app = app(&f);
    let res = enviar(&app, HttpRequest::new(Method::Get, "/api/teste/42"));
    assert_eq!(res.status, 401);

    como(&f, "Membro");
    let antes = execucoes();
    let res = enviar(&app, post("/api/teste"));
    assert_eq!(res.status, 403);
    assert_eq!(res.body_json()["code"], "ERR_ACESSO_NEGADO");
    assert_eq!(execucoes(), antes);

    como(&f, "Membro");
    let res = enviar(
        &app,
        HttpRequest::new(Method::Get, "/api/teste/42").header_value("x-dev-user-id", ADMIN),
    );
    assert_eq!(res.body_json()["id"], "42");
    let log = f.logger.0.borrow().last().expect("log").clone();
    assert_eq!(log.user_id.map(|u| u.to_string()), Some(ADMIN.to_string()));
    assert_eq!(log.route_pattern, "/api/teste/{id}");
}

#[test]
fn origem_tipo_e_tamanho() {
    let f = fakes();
    let app = app(&f);
    let base = || post("/api/teste").header_value("host", "localhost:8787");

    for origin in ["http://mal.example.com", "null"] {
        como(&f, "Admin");
        assert_eq!(
            enviar(&app, base().header_value("origin", origin)).status,
            403
        );
    }
    como(&f, "Admin");
    let ok = base().header_value("origin", "http://localhost:8787");
    assert_eq!(enviar(&app, ok).status, 201);

    como(&f, "Admin");
    let mut texto = base().header_value("content-type", "text/plain");
    texto.body = b"x".to_vec();
    assert_eq!(enviar(&app, texto).status, 400);

    como(&f, "Admin");
    let grande = base().json_body(&serde_json::json!({ "x": "a".repeat(65 * 1024) }));
    let res = enviar(&app, grande);
    assert_eq!(res.status, 413);
    assert_eq!(res.body_json()["code"], "ERR_PAYLOAD_GRANDE");
}

#[test]
fn chave_de_idempotencia_invalida_ou_ausente() {
    let f = fakes();
    let app = app(&f);
    let antes = execucoes();
    como(&f, "Admin");
    let res = enviar(&app, post("/api/teste/obrigatoria"));
    assert_eq!(res.body_json()["code"], "ERR_IDEMPOTENCY_KEY_INVALIDA");
    for chave in ["abc", "zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz"] {
        como(&f, "Admin");
        let res = enviar(
            &app,
            post("/api/teste").header_value("idempotency-key", chave),
        );
        assert_eq!(res.status, 422);
    }
    assert_eq!(execucoes(), antes);
}

fn registro(status: i64, user_id: &str, hash: &str) -> Row {
    row(&[
        ("user_id", user_id.into()),
        ("request_hash", hash.into()),
        ("status_code", status.into()),
        (
            "response_body",
            if status == 204 {
                "".into()
            } else {
                "{\"id\":\"salvo\"}".into()
            },
        ),
    ])
}

/// Envia a rota com chave e devolve a resposta.
fn com_chave(f: &Fakes, app: &App, query: &str) -> HttpResponse {
    como(f, "Admin");
    let mut req = post("/api/teste").header_value("idempotency-key", CHAVE);
    if !query.is_empty() {
        req = req.query_value("status", query);
    }
    enviar(app, req)
}

#[test]
fn chave_nova_executa_e_salva_ou_libera() {
    let f = fakes();
    let app = app(&f);
    let nova = || f.db.push(vec![affected(0), affected(1), rows(vec![])]);

    // A fila segue a ordem das chamadas: usuário, depois o claim.
    for (status, inicio) in [("201", "UPDATE"), ("422", "UPDATE"), ("503", "DELETE")] {
        como(&f, "Admin");
        nova();
        let req = post("/api/teste")
            .header_value("idempotency-key", CHAVE)
            .query_value("status", status);
        let res = enviar(&app, req);
        assert_eq!(res.status.to_string(), status);
        let ultimo = f.db.sql().last().cloned().expect("sql");
        assert!(ultimo.starts_with(inicio), "{status}");
    }
}

#[test]
fn chave_repetida_reutilizada_ou_em_andamento() {
    let f = fakes();
    let app = app(&f);
    // Descobre o hash que o pipeline calcula para esta requisição.
    como(&f, "Admin");
    f.db.push(vec![affected(0), affected(1), rows(vec![])]);
    enviar(
        &app,
        post("/api/teste").header_value("idempotency-key", CHAVE),
    );
    let hash = match &f.db.calls.borrow()[1].stmts[1].args[2] {
        genova_core::application::ports::DbValue::Text(v) => v.clone(),
        outro => format!("{outro:?}"),
    };
    assert_eq!(hash.len(), 64);

    let antes = execucoes();
    let responder = |linhas: Vec<Row>| {
        como(&f, "Admin");
        f.db.push(vec![affected(0), affected(0), rows(linhas)]);
        enviar(
            &app,
            post("/api/teste").header_value("idempotency-key", CHAVE),
        )
    };
    let res = responder(vec![registro(201, ADMIN, &hash)]);
    assert_eq!(
        (res.status, res.body_json()["id"].as_str()),
        (201, Some("salvo"))
    );
    let res = responder(vec![registro(204, ADMIN, &hash)]);
    assert_eq!((res.status, res.body.len()), (204, 0));
    assert_eq!(
        responder(vec![registro(102, ADMIN, &hash)]).body_json()["code"],
        "ERR_IDEMPOTENCY_EM_ANDAMENTO"
    );
    assert_eq!(responder(vec![]).status, 409);
    assert_eq!(
        responder(vec![registro(201, ADMIN, "outro")]).body_json()["code"],
        "ERR_IDEMPOTENCY_KEY_REUSADA"
    );
    assert_eq!(responder(vec![registro(201, "outro", &hash)]).status, 422);
    assert_eq!(responder(vec![registro(70_000, ADMIN, &hash)]).status, 500);
    assert_eq!(execucoes(), antes);
}

#[test]
fn falhas_da_idempotencia() {
    let f = fakes();
    let app = app(&f);
    como(&f, "Admin");
    f.db.push_err(DbError::Unavailable);
    let res = enviar(
        &app,
        post("/api/teste").header_value("idempotency-key", CHAVE),
    );
    assert_eq!(res.status, 503);

    for status in ["201", "503"] {
        como(&f, "Admin");
        f.db.push(vec![affected(0), affected(1), rows(vec![])]);
        f.db.push_err(DbError::Unavailable);
        let req = post("/api/teste")
            .header_value("idempotency-key", CHAVE)
            .query_value("status", status);
        assert_eq!(enviar(&app, req).status, 503);
    }
    // Sem chave numa rota opcional não há claim.
    como(&f, "Admin");
    assert_eq!(
        enviar(&app, post("/api/teste").query_value("status", "204")).status,
        204
    );
    let res = com_chave(&f, &app, "");
    assert_eq!(res.status, 409);
}

#[test]
fn router_prefere_literais_e_curingas() {
    let mut r = Router::default();
    r.get("/api/a/{id}", Acao::Sessao, eco);
    r.get("/api/a/novo", Acao::Sessao, eco);
    r.get("/api/f/{*key}", Acao::Sessao, eco);

    let (rota, params) = r.find(Method::Get, "/api/a/novo").expect("literal");
    assert_eq!((rota.pattern, params.len()), ("/api/a/novo", 0));
    assert_eq!(r.find(Method::Get, "/api/a/7").expect("param").1["id"], "7");
    assert_eq!(
        r.find(Method::Get, "/api/f/x/y.pdf").expect("curinga").1["key"],
        "x/y.pdf"
    );
    for caminho in [
        "/api/a",
        "/api/a/",
        "/api/a/7/x",
        "/api/f",
        "/api/f/",
        "/api/b/7",
    ] {
        assert!(r.find(Method::Get, caminho).is_none(), "{caminho}");
    }
    assert!(r.find(Method::Post, "/api/a/7").is_none());
    assert_eq!(r.routes().len(), 3);
}

#[test]
fn tabela_de_rotas_da_fundacao() {
    let f = fakes();
    let router = rotas(&f.state);
    let existe = |m, p| router.find(m, p).is_some();
    assert!(existe(Method::Get, "/api/auth/me"));
    assert!(existe(Method::Post, "/api/auth/logout"));
    assert!(existe(Method::Get, "/api/auth/dev-usuarios"));
    assert!(existe(Method::Post, "/api/auth/convites/aceitar"));
    assert!(existe(Method::Put, "/api/_local-storage/a/b"));
}

#[test]
fn tipos_http() {
    for (texto, metodo) in [
        ("GET", Method::Get),
        ("POST", Method::Post),
        ("PUT", Method::Put),
        ("PATCH", Method::Patch),
        ("DELETE", Method::Delete),
        ("OTHER", Method::Other),
    ] {
        assert_eq!(Method::parse(texto), metodo);
        assert_eq!(metodo.as_str(), texto);
    }
    assert!(!Method::Get.is_mutation() && Method::Patch.is_mutation());

    let req = HttpRequest::new(Method::Get, "/");
    assert_eq!(req.cookie("a"), None);
    assert!(req.param("id").is_err());
    assert_eq!(
        req.parse_json::<u32>().expect_err("json").code,
        "ERR_JSON_INVALIDO"
    );
    let pagina = req.paginacao().expect("padrao");
    assert_eq!((pagina.page, pagina.page_size, pagina.offset()), (1, 20, 0));
    let req = req.query_value("page", "3").query_value("page_size", "500");
    let pagina = req.paginacao().expect("limitada");
    assert_eq!((pagina.page_size, pagina.offset()), (100, 200));
    let lista = pagina.envelope(&[1, 2], 2).body_json();
    assert_eq!(
        (lista["total"].as_i64(), lista["page"].as_i64()),
        (Some(2), Some(3))
    );
    for (nome, valor) in [("page", "0"), ("page_size", "x")] {
        let erro = HttpRequest::new(Method::Get, "/")
            .query_value(nome, valor)
            .paginacao()
            .expect_err(nome);
        assert_eq!(erro.fields[0].field, nome);
    }
    assert_eq!(
        HttpResponse::empty(200).body_json(),
        serde_json::Value::Null
    );
    assert_ne!(Escopo::Global, Escopo::Negado);
}

#[test]
fn rota_publica_tambem_confere_origem() {
    let f = fakes();
    let req = HttpRequest::new(Method::Post, "/api/auth/convites/aceitar")
        .header_value("host", "localhost:8787")
        .header_value("origin", "http://mal.example.com");
    assert_eq!(enviar(&App::new(f.state.clone()), req).status, 403);
}

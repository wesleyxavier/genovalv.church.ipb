//! Dev-auth, sessão, `me`, logout, dev-usuarios, convites e rotina.

use chrono::Duration;
use futures_executor::block_on;
use genova_core::application::auth::hash_token;
use genova_core::application::ports::{DbError, DbValue, IdentityProviderPort, MailerPort, Row};
use genova_core::application::{DevAuthConfig, rotina};
use genova_core::domain::shared::DEFAULT_CHURCH_ID;
use genova_core::infrastructure::mailer::SimulatedMailer;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{
    CallKind, FakeIdentityProvider, FakeMailer, Fakes, affected, fakes, row, rows,
};
use std::rc::Rc;

const ADMIN: &str = "01930000-0000-7000-8000-000000000002";

fn membro(perfil: &str, email: Option<&str>) -> Row {
    row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", email.map(String::from).into()),
    ])
}

fn sessao(expires_at: &str) -> Row {
    row(&[
        ("indexeddb_key_b64", "CHAVE".into()),
        ("expires_at", expires_at.into()),
        ("device_expires_at", "2026-12-21T12:00:00Z".into()),
        ("nome_exibicao", "Exemplo".into()),
    ])
}

fn sessao_guard(expires_at: &str, device: &str) -> Row {
    row(&[
        ("user_id", ADMIN.into()),
        ("expires_at", expires_at.into()),
        ("device_expires_at", device.into()),
        ("perfil", "Secretaria".into()),
    ])
}

fn enviar(f: &Fakes, req: HttpRequest) -> HttpResponse {
    block_on(App::new(f.state.clone()).handle(req))
}

fn me() -> HttpRequest {
    HttpRequest::new(Method::Get, "/api/auth/me")
}

#[test]
fn me_por_env_cria_sessao_e_envia_cookie() {
    let mut f = fakes();
    f.state.config.dev_auth = Some(DevAuthConfig {
        user_id: Some(ADMIN.into()),
        perfil: Some("Admin".into()),
    });
    f.db.push_rows(vec![membro("Membro", None)]);
    f.db.push(vec![
        affected(1),
        affected(0),
        rows(vec![sessao("2026-12-14T12:30:00Z")]),
    ]);

    let res = enviar(&f, me());
    assert_eq!(res.status, 200);
    let body = res.body_json();
    assert_eq!(body["perfil"], "Admin");
    assert_eq!(body["usuario"]["id"], ADMIN);
    assert_eq!(body["indexeddb_key_b64"], "CHAVE");
    assert_eq!(body["expires_at"], "2026-12-14T12:30:00Z");
    assert_eq!(body["device_expires_at"], "2026-12-21T12:00:00Z");
    assert!(body.get("novo_token").is_none());
    assert!(body["permissoes"].as_array().expect("lista").len() > 10);

    let cookie = res.header("set-cookie").expect("cookie");
    for parte in [
        "__Host-session=",
        "HttpOnly",
        "Secure",
        "SameSite=Strict",
        "Path=/",
        "Max-Age=604800",
    ] {
        assert!(cookie.contains(parte), "{parte}");
    }
    let calls = f.db.calls.borrow();
    assert_eq!(calls[1].kind, CallKind::Transaction);
    // Copia a chave anterior antes de limpar as sessões expiradas.
    assert!(calls[1].stmts[0].sql.contains("COALESCE"));
    assert!(calls[1].stmts[1].sql.starts_with("DELETE FROM sessoes"));
    let token = cookie.split(['=', ';']).nth(1).expect("token");
    assert_eq!(calls[1].stmts[0].args[0], DbValue::from(hash_token(token)));
}

#[test]
fn me_reutiliza_sessao_do_cookie() {
    let f = fakes();
    f.db.push_rows(vec![membro("Tesouraria", None)]);
    f.db.push_rows(vec![sessao("2026-12-14T12:20:00Z")]);
    let req = me()
        .header_value("x-dev-user-id", ADMIN)
        .header_value("cookie", "a=1; __Host-session=tok");

    let res = enviar(&f, req);
    assert_eq!(res.status, 200);
    // Só o usuário informado: perfil vem do banco.
    assert_eq!(res.body_json()["perfil"], "Tesouraria");
    assert!(res.header("set-cookie").is_none());
    assert_eq!(f.db.calls.borrow().len(), 2);
}

#[test]
fn me_com_cookie_de_outro_usuario_cria_sessao_nova() {
    let f = fakes();
    f.db.push_rows(vec![membro("Membro", None)]);
    f.db.push_rows(vec![]);
    f.db.push(vec![affected(1), affected(1), rows(vec![sessao("x")])]);
    let req = me()
        .header_value("x-dev-user-id", ADMIN)
        .header_value("cookie", "__Host-session=velho");
    let res = enviar(&f, req);
    assert_eq!(res.status, 200);
    assert!(res.header("set-cookie").is_some());
}

#[test]
fn me_sem_linha_criada_e_erro_interno() {
    let f = fakes();
    f.db.push_rows(vec![membro("Membro", None)]);
    let res = enviar(&f, me().header_value("x-dev-user-id", ADMIN));
    assert_eq!(res.status, 500);
}

#[test]
fn dev_auth_precedencia_e_recusas() {
    // Header de perfil vence o banco e o env.
    let f = fakes();
    f.db.push_rows(vec![membro("Admin", None)]);
    let req = me()
        .header_value("x-dev-user-id", ADMIN)
        .header_value("x-dev-profile", "Membro");
    f.db.push_rows(vec![sessao("2026-12-14T12:20:00Z")]);
    let res = enviar(&f, req.header_value("cookie", "__Host-session=t"));
    assert_eq!(res.body_json()["perfil"], "Membro");

    // Env sem perfil: usa o do banco.
    let mut f = fakes();
    f.state.config.dev_auth = Some(DevAuthConfig {
        user_id: Some(ADMIN.into()),
        perfil: None,
    });
    f.db.push_rows(vec![membro("LiderCelula", None)]);
    f.db.push_rows(vec![sessao("2026-12-14T12:20:00Z")]);
    let res = enviar(&f, me().header_value("cookie", "__Host-session=t"));
    assert_eq!(res.body_json()["perfil"], "LiderCelula");

    // Usuário mal formado, inexistente ou inativo, e perfil inválido.
    let f = fakes();
    assert_eq!(
        enviar(&f, me().header_value("x-dev-user-id", "nao-uuid")).status,
        401
    );
    assert_eq!(
        enviar(&f, me().header_value("x-dev-user-id", ADMIN)).status,
        401
    );
    f.db.push_rows(vec![membro("Admin", None)]);
    let req = me()
        .header_value("x-dev-user-id", ADMIN)
        .header_value("x-dev-profile", "Root");
    assert_eq!(enviar(&f, req).status, 401);
}

#[test]
fn dev_auth_fora_de_dev_responde_500_sem_tocar_no_banco() {
    let mut f = fakes();
    f.state.config.app_env = "prod".into();
    let res = enviar(&f, HttpRequest::new(Method::Get, "/api/health"));
    assert_eq!(res.status, 500);
    assert_eq!(res.body_json()["code"], "ERR_INTERNO");
    assert!(f.db.calls.borrow().is_empty());
}

#[test]
fn sem_dev_auth_headers_sao_ignorados() {
    let mut f = fakes();
    f.state.config.dev_auth = None;
    f.state.config.app_env = "prod".into();
    let req = me()
        .header_value("x-dev-user-id", ADMIN)
        .header_value("x-dev-profile", "Admin");
    assert_eq!(enviar(&f, req).status, 401);
    assert!(f.db.calls.borrow().is_empty());
    let dev = HttpRequest::new(Method::Get, "/api/auth/dev-usuarios");
    assert_eq!(enviar(&f, dev).status, 404);
}

#[test]
fn sessao_por_cookie_renova_ate_o_limite_do_aparelho() {
    let mut f = fakes();
    f.state.config.dev_auth = None;
    let req = || me().header_value("cookie", "__Host-session=tok");

    // Faltam 5 min: renova para agora + 30 min.
    f.db.push_rows(vec![sessao_guard(
        "2026-12-14T12:05:00Z",
        "2026-12-20T00:00:00Z",
    )]);
    f.db.push_rows(vec![]);
    f.db.push_rows(vec![sessao("2026-12-14T12:30:00Z")]);
    let res = enviar(&f, req());
    assert_eq!(res.body_json()["perfil"], "Secretaria");
    assert_eq!(
        f.db.calls.borrow()[1].stmts[0].args[0],
        DbValue::from("2026-12-14T12:30:00Z")
    );

    // Limite do aparelho já alcançado: não escreve.
    f.db.calls.borrow_mut().clear();
    f.db.push_rows(vec![sessao_guard(
        "2026-12-14T12:10:00Z",
        "2026-12-14T12:10:00Z",
    )]);
    f.db.push_rows(vec![sessao("2026-12-14T12:10:00Z")]);
    assert_eq!(enviar(&f, req()).status, 200);
    assert_eq!(f.db.calls.borrow().len(), 2);

    // Expirada ou desconhecida.
    assert_eq!(enviar(&f, req()).status, 401);
    // Sem cookie.
    assert_eq!(enviar(&f, me()).status, 401);
}

#[test]
fn sessao_com_dados_corrompidos() {
    let mut f = fakes();
    f.state.config.dev_auth = None;
    let casos = [
        sessao_guard("ontem", "2026-12-20T00:00:00Z"),
        sessao_guard("2026-12-14T12:05:00Z", "ontem"),
        row(&[("user_id", "x".into()), ("perfil", "Admin".into())]),
    ];
    for linha in casos {
        f.db.push_rows(vec![linha]);
        assert_eq!(
            enviar(&f, me().header_value("cookie", "__Host-session=t")).status,
            500
        );
    }
}

#[test]
fn logout_apaga_sessao_e_expira_cookie() {
    let f = fakes();
    f.db.push_rows(vec![membro("Membro", None)]);
    let req = HttpRequest::new(Method::Post, "/api/auth/logout")
        .header_value("x-dev-user-id", ADMIN)
        .header_value("cookie", "__Host-session=tok");
    let res = enviar(&f, req);
    assert_eq!(res.status, 204);
    assert!(
        res.header("set-cookie")
            .expect("cookie")
            .contains("Max-Age=0")
    );
    let sql = f.db.sql();
    assert!(sql[1].starts_with("DELETE FROM sessoes WHERE id = ?"));

    // Sem cookie não há o que apagar.
    f.db.push_rows(vec![membro("Membro", None)]);
    let req =
        HttpRequest::new(Method::Post, "/api/auth/logout").header_value("x-dev-user-id", ADMIN);
    assert_eq!(enviar(&f, req).status, 204);
    assert_eq!(f.db.sql().len(), 3);
}

#[test]
fn dev_usuarios_lista_ativos() {
    let f = fakes();
    f.db.push_rows(vec![row(&[
        ("id", ADMIN.into()),
        ("nome_exibicao", "Exemplo 1".into()),
        ("perfil", "Admin".into()),
    ])]);
    let res = enviar(&f, HttpRequest::new(Method::Get, "/api/auth/dev-usuarios"));
    assert_eq!(res.body_json()["items"][0]["perfil"], "Admin");
    f.db.push_err(DbError::Unavailable);
    let res = enviar(&f, HttpRequest::new(Method::Get, "/api/auth/dev-usuarios"));
    assert_eq!(res.status, 503);
}

fn convite(body: serde_json::Value) -> HttpRequest {
    HttpRequest::new(Method::Post, "/api/auth/convites")
        .header_value("x-dev-user-id", ADMIN)
        .json_body(&body)
}

fn aceite(body: serde_json::Value) -> HttpRequest {
    HttpRequest::new(Method::Post, "/api/auth/convites/aceitar").json_body(&body)
}

#[test]
fn convites_desabilitados_sem_prod_cloud() {
    let f = fakes();
    f.db.push_rows(vec![membro("Admin", None)]);
    let res = enviar(&f, convite(serde_json::json!({ "membro_id": ADMIN })));
    assert_eq!(res.status, 501);
    assert_eq!(res.body_json()["code"], "ERR_FUNCIONALIDADE_DESABILITADA");
    assert_eq!(
        enviar(&f, aceite(serde_json::json!({ "token": "x" }))).status,
        501
    );
}

#[test]
fn convite_cria_envia_e_aceita_uma_vez() {
    let mut f = fakes();
    let mailer = Rc::new(FakeMailer::default());
    f.state.mailer = Some(mailer.clone());
    let pedido = serde_json::json!({ "membro_id": ADMIN });

    f.db.push_rows(vec![membro("Admin", None)]);
    f.db.push_rows(vec![membro("Membro", Some("pessoa1@example.com"))]);
    let res = enviar(&f, convite(pedido.clone()));
    assert_eq!(res.status, 201);
    assert_eq!(res.body_json()["id"], ADMIN);
    let (email, token) = mailer.enviados.borrow()[0].clone();
    assert_eq!(email, "pessoa1@example.com");
    assert_eq!(token.len(), 43);
    assert_eq!(
        res.body_json()["link_simulado"],
        format!("/ativar#token={token}")
    );
    // Só o hash é persistido, com validade de 24 h.
    let insert = f.db.calls.borrow()[2].stmts[0].clone();
    assert_eq!(insert.args[0], DbValue::from(hash_token(&token)));
    assert_eq!(insert.args[4], DbValue::from("2026-12-15T12:00:00Z"));

    f.db.push(vec![
        affected(1),
        affected(1),
        rows(vec![row(&[("membro_id", ADMIN.into())])]),
    ]);
    let aceito = enviar(&f, aceite(serde_json::json!({ "token": token })));
    assert_eq!(aceito.status, 200);
    assert_eq!(aceito.body_json()["usuario_id"], ADMIN);
    assert!(
        aceito
            .header("set-cookie")
            .is_some_and(|c| c.starts_with("__Host-session=") && c.contains("HttpOnly"))
    );
    // Convite e sessão na mesma transação.
    let ultima = f.db.calls.borrow().last().cloned().expect("chamada");
    assert_eq!(ultima.kind, CallKind::Transaction);
    assert!(ultima.stmts[1].sql.contains("changes() = 1"));
    let res = enviar(&f, aceite(serde_json::json!({ "token": token })));
    assert_eq!(res.status, 422);
    assert_eq!(res.body_json()["code"], "ERR_CONVITE_INVALIDO");
    assert_eq!(enviar(&f, aceite(serde_json::json!({}))).status, 400);
}

#[test]
fn convite_falhas() {
    let mut f = fakes();
    let mailer = Rc::new(FakeMailer::default());
    f.state.mailer = Some(mailer.clone());
    let pedido = serde_json::json!({ "membro_id": ADMIN });
    let admin = || vec![membro("Admin", None)];

    f.db.push_rows(admin());
    assert_eq!(
        enviar(&f, convite(serde_json::json!({ "membro_id": "x" }))).status,
        404
    );
    f.db.push_rows(admin());
    assert_eq!(enviar(&f, convite(serde_json::json!({}))).status, 400);
    f.db.push_rows(admin());
    assert_eq!(enviar(&f, convite(pedido.clone())).status, 404);
    f.db.push_rows(admin());
    f.db.push_rows(vec![membro("Membro", None)]);
    assert_eq!(
        enviar(&f, convite(pedido.clone())).body_json()["code"],
        "ERR_MEMBRO_SEM_EMAIL"
    );
    mailer.falhar.set(true);
    f.db.push_rows(admin());
    f.db.push_rows(vec![membro("Membro", Some("p@example.com"))]);
    assert_eq!(
        enviar(&f, convite(pedido)).body_json()["code"],
        "ERR_ENVIO_CONVITE"
    );
}

#[test]
fn identity_provider_fake() {
    let idp = FakeIdentityProvider;
    assert_eq!(
        block_on(idp.validar_token("fake:sub-1")),
        Ok("sub-1".to_string())
    );
    assert!(block_on(idp.validar_token("outro")).is_err());
}

#[test]
fn rotina_diaria_limpa_vencidos() {
    let f = fakes();
    f.db.push(vec![affected(2), affected(3)]);
    let resumo = block_on(rotina::executar(&f.state)).expect("rotina");
    assert_eq!(
        (
            resumo.idempotency_keys,
            resumo.sessoes,
            resumo.membros,
            resumo.arquivos
        ),
        (2, 3, 0, 0)
    );
    let calls = f.db.calls.borrow();
    assert!(calls[0].stmts[1].sql.contains("device_expires_at <= ?"));
    assert_eq!(calls[0].stmts[1].args[0], DbValue::from(DEFAULT_CHURCH_ID));
    drop(calls);

    f.clock.advance(Duration::days(1));
    f.db.push_err(DbError::Unavailable);
    assert_eq!(
        block_on(rotina::executar(&f.state))
            .expect_err("erro")
            .status,
        503
    );
}

#[test]
fn convite_sem_link_fora_do_modo_de_desenvolvimento_e_so_admin_convida_perfis_com_acesso() {
    let mut f = fakes();
    f.state.mailer = Some(Rc::new(FakeMailer::default()));
    let pedido = serde_json::json!({ "membro_id": ADMIN });

    f.db.push_rows(vec![membro("Secretaria", None)]);
    f.db.push_rows(vec![membro("Tesouraria", Some("pessoa1@example.com"))]);
    assert_eq!(enviar(&f, convite(pedido.clone())).status, 403);

    f.state.config.dev_auth = None;
    f.db.push_rows(vec![sessao_guard(
        "2026-12-14T12:10:00Z",
        "2026-12-21T12:00:00Z",
    )]);
    f.db.push(vec![affected(1)]);
    f.db.push_rows(vec![membro("Membro", Some("pessoa1@example.com"))]);
    let req = HttpRequest::new(Method::Post, "/api/auth/convites")
        .header_value("cookie", "__Host-session=abc")
        .header_value("origin", "http://localhost")
        .header_value("host", "localhost")
        .json_body(&pedido);
    let res = enviar(&f, req);
    assert_eq!(res.status, 201);
    assert!(res.body_json().get("link_simulado").is_none());
}

fn link(body: serde_json::Value) -> HttpRequest {
    HttpRequest::new(Method::Post, "/api/auth/link").json_body(&body)
}

#[test]
fn link_de_acesso_responde_igual_para_qualquer_email() {
    let mut f = fakes();
    let pedido = serde_json::json!({ "email": " Pessoa1@Example.com " });
    assert_eq!(enviar(&f, link(pedido.clone())).status, 501);

    let mailer = Rc::new(FakeMailer::default());
    f.state.mailer = Some(mailer.clone());
    // E-mail desconhecido: nada gravado, nada enviado.
    let neutra = enviar(&f, link(pedido.clone()));
    assert_eq!(neutra.status, 202);
    assert!(mailer.enviados.borrow().is_empty());

    f.db.push(vec![affected(1)]);
    let enviada = enviar(&f, link(pedido.clone()));
    assert_eq!((enviada.status, enviada.body), (202, neutra.body.clone()));
    assert_eq!(mailer.enviados.borrow()[0].0, "pessoa1@example.com");

    // Falha de envio não muda a resposta.
    mailer.falhar.set(true);
    f.db.push(vec![affected(1)]);
    assert_eq!(enviar(&f, link(pedido)).status, 202);

    let invalido = enviar(&f, link(serde_json::json!({ "email": "x" })));
    assert_eq!(invalido.body_json()["code"], "ERR_EMAIL_INVALIDO");
    assert_eq!(enviar(&f, link(serde_json::json!({}))).status, 400);
    f.db.push_err(DbError::Unavailable);
    assert_eq!(
        enviar(&f, link(serde_json::json!({ "email": "a@b.co" }))).status,
        503
    );
}

#[test]
fn encerrar_sessoes_apaga_todas_e_expira_o_cookie() {
    let f = fakes();
    f.db.push_rows(vec![membro("Membro", None)]);
    let req = HttpRequest::new(Method::Post, "/api/auth/sessoes/encerrar")
        .header_value("x-dev-user-id", ADMIN)
        .json_body(&serde_json::json!({}));
    let res = enviar(&f, req);
    assert_eq!(res.status, 204);
    assert!(
        res.header("set-cookie")
            .is_some_and(|c| c.contains("Max-Age=0"))
    );
    let sql = f.db.sql().join("\n");
    assert!(sql.contains("DELETE FROM sessoes WHERE church_id = ? AND user_id = ?"));
    assert!(sql.contains("INSERT INTO auditoria_acoes"));

    f.db.push_rows(vec![membro("Membro", None)]);
    f.db.push_err(DbError::Unavailable);
    let req = HttpRequest::new(Method::Post, "/api/auth/sessoes/encerrar")
        .header_value("x-dev-user-id", ADMIN)
        .json_body(&serde_json::json!({}));
    assert_eq!(enviar(&f, req).status, 503);
}

#[test]
fn mailer_simulado_nao_envia_e_nao_falha() {
    assert_eq!(
        block_on(SimulatedMailer.enviar_convite("p@example.com", "t")),
        Ok(())
    );
}

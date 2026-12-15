//! Sessão, chave offline, convites e rotina diária contra o `sqld`.

mod common;

use std::rc::Rc;

use chrono::Duration;
use common::Igreja;
use genova_core::application::ports::Stmt;
use genova_core::application::rotina;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::FakeMailer;

fn cookie(res: &HttpResponse) -> String {
    let header = res.header("set-cookie").expect("set-cookie");
    header.split(';').next().expect("par").to_string()
}

fn me(cookie: &str) -> HttpRequest {
    HttpRequest::new(Method::Get, "/api/auth/me").header_value("cookie", cookie)
}

#[tokio::test(flavor = "current_thread")]
async fn sessao_chave_offline_e_logout() {
    let mut igreja = Igreja::nova().await;

    let primeiro = igreja
        .enviar(igreja.como_admin(Method::Get, "/api/auth/me"))
        .await;
    assert_eq!(primeiro.status, 200);
    let chave = primeiro.body_json()["indexeddb_key_b64"].clone();
    assert_eq!(chave.as_str().map(str::len), Some(44));
    let c1 = cookie(&primeiro);

    // Reuso: mesma chave, sem novo cookie.
    let reuso = igreja
        .enviar(
            igreja
                .como_admin(Method::Get, "/api/auth/me")
                .header_value("cookie", &c1),
        )
        .await;
    assert!(reuso.header("set-cookie").is_none());
    assert_eq!(reuso.body_json()["indexeddb_key_b64"], chave);

    // Sessão por cookie, sem dev-auth.
    let dev = igreja.sem_dev_auth();
    igreja.fakes.clock.advance(Duration::minutes(20));
    let renovada = igreja.enviar(me(&c1)).await;
    assert_eq!(renovada.status, 200);
    assert_eq!(renovada.body_json()["expires_at"], "2026-12-14T12:50:00Z");

    // Expirada: 401. Um novo acesso no prazo do aparelho preserva a chave.
    igreja.fakes.clock.advance(Duration::hours(1));
    assert_eq!(igreja.enviar(me(&c1)).await.status, 401);
    igreja.state.config.dev_auth = dev;
    let novo = igreja
        .enviar(igreja.como_admin(Method::Get, "/api/auth/me"))
        .await;
    assert_eq!(novo.body_json()["indexeddb_key_b64"], chave);
    assert_eq!(
        igreja.contar("sessoes").await,
        1,
        "expiradas removidas na mesma transacao"
    );

    let c2 = cookie(&novo);
    let logout = igreja
        .como_admin(Method::Post, "/api/auth/logout")
        .header_value("cookie", &c2);
    assert_eq!(igreja.enviar(logout).await.status, 204);
    assert_eq!(igreja.contar("sessoes").await, 0);

    // Depois do logout a chave é destruída.
    let depois = igreja
        .enviar(igreja.como_admin(Method::Get, "/api/auth/me"))
        .await;
    assert_ne!(depois.body_json()["indexeddb_key_b64"], chave);
}

#[tokio::test(flavor = "current_thread")]
async fn convite_de_uso_unico() {
    let mut igreja = Igreja::nova().await;
    let mailer = Rc::new(FakeMailer::default());
    igreja.state.mailer = Some(mailer.clone());

    let criar = igreja
        .como_admin(Method::Post, "/api/auth/convites")
        .json_body(&serde_json::json!({ "membro_id": igreja.admin }));
    assert_eq!(igreja.enviar(criar).await.status, 201);
    let token = mailer.enviados.borrow()[0].1.clone();

    let aceitar = || {
        HttpRequest::new(Method::Post, "/api/auth/convites/aceitar")
            .json_body(&serde_json::json!({ "token": token }))
    };
    let aceito = igreja.enviar(aceitar()).await;
    assert_eq!(aceito.status, 200);
    assert_eq!(aceito.body_json()["usuario_id"], igreja.admin.to_string());
    let cookie = aceito.header("set-cookie").expect("cookie").to_string();
    let repetido = igreja.enviar(aceitar()).await;
    assert_eq!(repetido.body_json()["code"], "ERR_CONVITE_INVALIDO");
    // Uma única sessão, e ela autentica sem o `dev-auth`.
    assert_eq!(igreja.contar("sessoes").await, 1);
    let sessao = cookie.split(';').next().expect("par").to_string();
    igreja.sem_dev_auth();
    let me = HttpRequest::new(Method::Get, "/api/auth/me").header_value("cookie", &sessao);
    assert_eq!(igreja.enviar(me).await.status, 200);
    assert_eq!(igreja.contar("sessoes").await, 1);
}

#[tokio::test(flavor = "current_thread")]
async fn rotina_so_remove_sessoes_apos_o_limite_do_aparelho() {
    let igreja = Igreja::nova().await;
    igreja
        .enviar(igreja.como_admin(Method::Get, "/api/auth/me"))
        .await;

    igreja.fakes.clock.advance(Duration::days(1));
    rotina::executar(&igreja.state).await.expect("rotina");
    assert_eq!(igreja.contar("sessoes").await, 1);

    igreja.fakes.clock.advance(Duration::days(7));
    let resumo = rotina::executar(&igreja.state).await.expect("rotina");
    assert_eq!(resumo.sessoes, 1);
    assert_eq!(igreja.contar("sessoes").await, 0);
}

#[tokio::test(flavor = "current_thread")]
async fn link_pedido_na_tela_publica_vale_uma_vez_a_cada_intervalo() {
    let mut igreja = Igreja::nova().await;
    let mailer = Rc::new(FakeMailer::default());
    igreja.state.mailer = Some(mailer.clone());

    let pedir = |email: &str| {
        HttpRequest::new(Method::Post, "/api/auth/link")
            .json_body(&serde_json::json!({ "email": email }))
    };
    for email in [
        "pessoa@example.com",
        "pessoa@example.com",
        "ninguem@example.com",
    ] {
        assert_eq!(igreja.enviar(pedir(email)).await.status, 202);
    }
    assert_eq!(mailer.enviados.borrow().len(), 1);
    assert_eq!(igreja.contar("convites_acesso").await, 1);

    // Membro inativo não recebe link nem aceita um convite antigo.
    let token = mailer.enviados.borrow()[0].1.clone();
    igreja
        .exec(Stmt::new("UPDATE membros SET ativo = 0 WHERE church_id = ?").bind(igreja.church_id))
        .await;
    let aceitar = HttpRequest::new(Method::Post, "/api/auth/convites/aceitar")
        .json_body(&serde_json::json!({ "token": token }));
    assert_eq!(
        igreja.enviar(aceitar).await.body_json()["code"],
        "ERR_CONVITE_INVALIDO"
    );
    assert_eq!(igreja.contar("sessoes").await, 0);
}

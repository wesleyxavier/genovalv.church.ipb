//! Painel, usuários, histórico, relatórios e configurações contra um `sqld` real.

mod common;

use common::Igreja;
use genova_core::application::ports::Stmt;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use serde_json::{Value, json};
use uuid::Uuid;

async fn enviar(
    igreja: &Igreja,
    quem: Uuid,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> HttpResponse {
    let mut req = HttpRequest::new(method, path).header_value("x-dev-user-id", &quem.to_string());
    if let Some(body) = body {
        req = req.json_body(&body);
    }
    igreja.enviar(req).await
}

async fn get(igreja: &Igreja, quem: Uuid, path: &str) -> Value {
    let mut partes = path.split('?');
    let caminho = partes.next().unwrap_or_default();
    let mut req =
        HttpRequest::new(Method::Get, caminho).header_value("x-dev-user-id", &quem.to_string());
    if let Some((nome, valor)) = partes.next().and_then(|q| q.split_once('=')) {
        req = req.query_value(nome, valor);
    }
    let res = igreja.enviar(req).await;
    assert_eq!(res.status, 200, "{path}: {:?}", res.body_json());
    res.body_json()
}

async fn post(igreja: &Igreja, path: &str) -> HttpResponse {
    enviar(igreja, igreja.admin, Method::Post, path, Some(json!({}))).await
}

#[tokio::test(flavor = "current_thread")]
async fn bloqueio_impede_o_acesso_e_o_ultimo_admin_fica_protegido() {
    let igreja = Igreja::nova().await;
    let membro = igreja.membro("Membro", None).await;
    let outro_admin = igreja.membro("Admin", None).await;

    let res = post(&igreja, &format!("/api/usuarios/{membro}/bloqueio")).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let res = enviar(&igreja, membro, Method::Get, "/api/auth/me", None).await;
    assert_eq!(res.status, 401);
    let res = post(&igreja, &format!("/api/usuarios/{membro}/desbloqueio")).await;
    assert_eq!(res.status, 204);
    get(&igreja, membro, "/api/auth/me").await;
    let res = post(&igreja, &format!("/api/usuarios/{membro}/revogacao")).await;
    assert_eq!(res.status, 204);

    // Admin bloqueado não conta: o outro passa a ser o último.
    let res = post(&igreja, &format!("/api/usuarios/{outro_admin}/bloqueio")).await;
    assert_eq!(res.status, 204);
    let corpo = json!({ "perfil": "Membro" });
    let path = format!("/api/membros/{}/inativacao", igreja.admin);
    let res = post(&igreja, &path).await;
    assert_eq!(res.body_json()["code"], "ERR_OPERACAO_PROTEGIDA");
    let res = enviar(
        &igreja,
        igreja.admin,
        Method::Put,
        &format!("/api/usuarios/{outro_admin}/perfil"),
        Some(corpo),
    )
    .await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());

    let usuarios = get(&igreja, igreja.admin, "/api/usuarios").await;
    assert_eq!(usuarios["total"], 3);
    let filtrado = get(&igreja, igreja.admin, "/api/usuarios?perfil=Admin").await;
    assert_eq!(filtrado["total"], 1);

    let historico = get(&igreja, igreja.admin, "/api/auditoria?dias=7").await;
    let acoes: Vec<&str> = historico["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|r| r["acao"].as_str())
        .collect();
    for acao in [
        "usuario.bloquear",
        "usuario.desbloquear",
        "usuario.revogar",
        "usuario.permissao",
        "acesso.entrar",
    ] {
        assert!(acoes.contains(&acao), "{acao}: {acoes:?}");
    }
    let autores = get(&igreja, igreja.admin, "/api/auditoria/usuarios").await;
    assert_eq!(autores["items"].as_array().map(Vec::len), Some(2));
}

#[tokio::test(flavor = "current_thread")]
async fn paineis_relatorios_e_configuracoes_usam_dados_reais() {
    let igreja = Igreja::nova().await;
    let membro = igreja.membro("Membro", None).await;
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO membros_extra (membro_id, church_id, data_nascimento) VALUES (?, ?, '1985-12-18')",
            )
            .bind(membro)
            .bind(igreja.church_id),
        )
        .await;

    let painel = get(&igreja, membro, "/api/painel/membro").await;
    assert_eq!(painel["inscricoes"], 0);
    let admin = get(&igreja, igreja.admin, "/api/painel/administrativo").await;
    assert_eq!(admin["membros"], 2);
    let mes = get(&igreja, igreja.admin, "/api/aniversariantes?mes=12").await;
    assert_eq!(mes["items"][0]["data"], "2026-12-18");

    let relatorio = get(&igreja, igreja.admin, "/api/relatorios?mes=2026-12").await;
    assert_eq!(relatorio["membros"]["total"], 2);
    assert_eq!(relatorio["contribuicoes"]["total_centavos"], 0);

    let dados = json!({ "nome": "Igreja Exemplo", "endereco": "Rua Exemplo, 123" });
    for _ in 0..2 {
        let res = enviar(
            &igreja,
            igreja.admin,
            Method::Put,
            "/api/configuracoes",
            Some(dados.clone()),
        )
        .await;
        assert_eq!(res.status, 204, "{:?}", res.body_json());
    }
    assert_eq!(get(&igreja, membro, "/api/configuracoes").await, dados);
    assert_eq!(igreja.contar("configuracoes").await, 1);
}

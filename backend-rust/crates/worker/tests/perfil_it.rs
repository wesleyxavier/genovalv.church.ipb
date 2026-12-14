//! Perfil próprio e família contra um `sqld` real: SQL, restrições e limpeza.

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
    let res = enviar(igreja, quem, Method::Get, path, None).await;
    assert_eq!(res.status, 200, "{path}: {:?}", res.body_json());
    res.body_json()
}

async fn definir(igreja: &Igreja, membro: Uuid, body: Value) -> HttpResponse {
    let path = format!("/api/membros/{membro}/familia");
    enviar(igreja, igreja.admin, Method::Put, &path, Some(body)).await
}

#[tokio::test(flavor = "current_thread")]
async fn edicao_propria_e_auditada_e_nao_muda_o_perfil() {
    let igreja = Igreja::nova().await;
    let eu = igreja.membro("Membro", None).await;
    let corpo = json!({
        "nome_completo": "Pessoa Nova",
        "telefone": "11900000001",
        "data_nascimento": "1985-01-12"
    });
    let res = enviar(&igreja, eu, Method::Put, "/api/perfil", Some(corpo)).await;
    assert_eq!(res.status, 204);

    let perfil = get(&igreja, eu, "/api/perfil").await;
    assert_eq!(perfil["nome_completo"], "Pessoa Nova");
    assert_eq!(perfil["data_nascimento"], "1985-01-12");
    assert_eq!(perfil["perfil"], "Membro");
    assert_eq!(igreja.contar("auditoria_acoes").await, 1);

    let proibido = json!({ "nome_completo": "Pessoa Nova", "perfil": "Admin" });
    let res = enviar(&igreja, eu, Method::Put, "/api/perfil", Some(proibido)).await;
    assert_eq!(res.status, 403);
    assert_eq!(get(&igreja, eu, "/api/perfil").await["perfil"], "Membro");
}

#[tokio::test(flavor = "current_thread")]
async fn familia_agrupa_pessoas_e_some_quando_fica_vazia() {
    let igreja = Igreja::nova().await;
    let um = igreja.membro("Membro", None).await;
    let dois = igreja.membro("Membro", None).await;

    let nova = json!({ "nova": "Família Exemplo" });
    assert_eq!(definir(&igreja, um, nova.clone()).await.status, 204);
    let duplicada = definir(&igreja, dois, nova).await;
    assert_eq!(duplicada.body_json()["code"], "ERR_FAMILIA_DUPLICADA");

    let familias = get(&igreja, igreja.admin, "/api/familias").await;
    let id = familias["items"][0]["id"].as_str().expect("id").to_string();
    assert_eq!(
        definir(&igreja, dois, json!({ "familia_id": id }))
            .await
            .status,
        204
    );
    let ficha = get(&igreja, igreja.admin, &format!("/api/membros/{um}")).await;
    assert_eq!(ficha["familia"], "Família Exemplo");
    assert_eq!(
        ficha["vinculos"]["familiares"].as_array().map(Vec::len),
        Some(1)
    );
    let lista = get(&igreja, igreja.admin, "/api/membros").await;
    let com_familia = lista["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter(|m| m["familia"] == "Família Exemplo")
        .count();
    assert_eq!(com_familia, 2);

    // Anonimizar apaga o vínculo; retirar a última pessoa apaga a família.
    let path = format!("/api/membros/{um}/anonimizacao");
    let res = enviar(&igreja, igreja.admin, Method::Post, &path, None).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    assert_eq!(igreja.contar("familias").await, 1);
    assert_eq!(definir(&igreja, dois, json!({})).await.status, 204);
    assert_eq!(igreja.contar("familias").await, 0);
}

#[tokio::test(flavor = "current_thread")]
async fn nascimento_acompanha_cadastro_e_atualizacao() {
    let igreja = Igreja::nova().await;
    let mut corpo = json!({
        "nome_completo": "Pessoa Exemplo",
        "nome_exibicao": "Exemplo",
        "data_nascimento": "1990-02-03",
        "consentimento_lgpd_versao": "1.0"
    });
    let res = enviar(
        &igreja,
        igreja.admin,
        Method::Post,
        "/api/membros",
        Some(corpo.clone()),
    )
    .await;
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    let id = res.body_json()["id"].as_str().expect("id").to_string();
    let path = format!("/api/membros/{id}");
    let ficha = get(&igreja, igreja.admin, &path).await;
    assert_eq!(ficha["data_nascimento"], "1990-02-03");

    corpo["data_nascimento"] = json!(null);
    let res = enviar(&igreja, igreja.admin, Method::Put, &path, Some(corpo)).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let ficha = get(&igreja, igreja.admin, &path).await;
    assert_eq!(ficha["data_nascimento"], Value::Null);

    // Sessões encerradas em todos os aparelhos.
    get(&igreja, igreja.admin, "/api/auth/me").await;
    let res = enviar(
        &igreja,
        igreja.admin,
        Method::Post,
        "/api/auth/sessoes/encerrar",
        Some(json!({})),
    )
    .await;
    assert_eq!(res.status, 204);
    let sql = "SELECT COUNT(*) AS n FROM sessoes WHERE church_id = ?";
    let result = igreja
        .state
        .db
        .query(Stmt::new(sql).bind(igreja.church_id))
        .await
        .expect("sql");
    assert_eq!(result.rows[0].int("n").expect("n"), 0);
}

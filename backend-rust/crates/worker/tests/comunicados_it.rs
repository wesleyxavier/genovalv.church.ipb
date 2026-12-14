//! Comunicados contra um `sqld` real: SQL, visibilidade, paginação e auditoria.

mod common;

use common::Igreja;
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

async fn listar(igreja: &Igreja, quem: Uuid) -> Value {
    let res = enviar(igreja, quem, Method::Get, "/api/comunicados", None).await;
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    res.body_json()
}

async fn criar(igreja: &Igreja, corpo: Value) -> String {
    let res = enviar(
        igreja,
        igreja.admin,
        Method::Post,
        "/api/comunicados",
        Some(corpo),
    )
    .await;
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    res.body_json()["id"].as_str().expect("id").to_string()
}

#[tokio::test(flavor = "current_thread")]
async fn membro_ve_somente_o_publicado_e_vigente() {
    let igreja = Igreja::nova().await;
    let membro = igreja.membro("Membro", None).await;
    let base = json!({ "titulo": "Aviso publicado", "conteudo": "Texto", "publicar": true });
    let publicado = criar(&igreja, base.clone()).await;
    let rascunho = criar(
        &igreja,
        json!({ "titulo": "Rascunho", "conteudo": "Texto" }),
    )
    .await;
    let mut agendado = base.clone();
    agendado["data_publicacao"] = json!("2027-01-10");
    criar(&igreja, agendado).await;
    let mut expirado = json!({ "titulo": "Vencido", "conteudo": "Texto" });
    expirado["data_publicacao"] = json!("2026-11-01");
    expirado["validade"] = json!("2026-11-30");
    let expirado = criar(&igreja, expirado).await;

    let lista = listar(&igreja, membro).await;
    assert_eq!(lista["total"], 1);
    assert_eq!(lista["items"][0]["id"], publicado.as_str());
    assert_eq!(listar(&igreja, igreja.admin).await["total"], 4);
    for id in [&rascunho, &expirado] {
        let path = format!("/api/comunicados/{id}");
        let res = enviar(&igreja, membro, Method::Get, &path, None).await;
        assert_eq!(res.status, 404);
    }
    // Publicar um vencido é recusado.
    let path = format!("/api/comunicados/{expirado}/publicacao");
    let res = enviar(&igreja, igreja.admin, Method::Post, &path, None).await;
    assert_eq!(res.status, 422);

    // Publicar o rascunho, editar e retirar.
    let path = format!("/api/comunicados/{rascunho}/publicacao");
    let res = enviar(&igreja, igreja.admin, Method::Post, &path, None).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let res = enviar(&igreja, igreja.admin, Method::Post, &path, None).await;
    assert_eq!(res.status, 409);
    assert_eq!(listar(&igreja, membro).await["total"], 2);

    let path = format!("/api/comunicados/{rascunho}");
    let corpo = json!({ "titulo": "Editado", "conteudo": "Novo texto" });
    let res = enviar(&igreja, igreja.admin, Method::Put, &path, Some(corpo)).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let res = enviar(&igreja, membro, Method::Get, &path, None).await;
    assert_eq!(res.body_json()["titulo"], "Editado");
    assert_eq!(res.body_json()["data_publicacao"], "2026-12-14");

    let retirada = format!("{path}/retirada");
    let res = enviar(&igreja, igreja.admin, Method::Post, &retirada, None).await;
    assert_eq!(res.status, 204);
    assert_eq!(listar(&igreja, membro).await["total"], 1);
    // criar x4, publicar, editar e retirar; recusas não auditam.
    assert_eq!(igreja.contar("auditoria_acoes").await, 7);
}

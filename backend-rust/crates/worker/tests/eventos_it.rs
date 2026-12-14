//! Eventos e inscrições contra um `sqld` real: SQL, chave única e estados.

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

async fn get(igreja: &Igreja, quem: Uuid, path: &str) -> Value {
    let res = enviar(igreja, quem, Method::Get, path, None).await;
    assert_eq!(res.status, 200, "{path}: {:?}", res.body_json());
    res.body_json()
}

async fn criar(igreja: &Igreja, titulo: &str, dia: &str, publicar: bool) -> String {
    let corpo = json!({
        "titulo": titulo, "inicio": format!("{dia}T19:00"), "fim": format!("{dia}T21:00"),
        "publicar": publicar
    });
    let res = enviar(
        igreja,
        igreja.admin,
        Method::Post,
        "/api/eventos",
        Some(corpo),
    )
    .await;
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    res.body_json()["id"].as_str().expect("id").to_string()
}

#[tokio::test(flavor = "current_thread")]
async fn agenda_inscricoes_e_cancelamento() {
    let igreja = Igreja::nova().await;
    let membro = igreja.membro("Membro", None).await;
    let publicado = criar(&igreja, "Conferência", "2026-12-20", true).await;
    let rascunho = criar(&igreja, "Rascunho", "2026-12-21", false).await;
    let passado = criar(&igreja, "Passado", "2026-12-01", true).await;
    criar(&igreja, "Outro mês", "2027-01-05", true).await;

    let agenda = get(&igreja, membro, "/api/eventos").await;
    assert_eq!(agenda["items"].as_array().map(Vec::len), Some(2));
    let gestao = get(&igreja, igreja.admin, "/api/eventos").await;
    assert_eq!(gestao["items"].as_array().map(Vec::len), Some(3));

    let inscricao = format!("/api/eventos/{publicado}/inscricao");
    for _ in 0..2 {
        let res = enviar(&igreja, membro, Method::Put, &inscricao, None).await;
        assert_eq!(res.status, 204, "{:?}", res.body_json());
    }
    assert_eq!(igreja.contar("inscricoes").await, 1);
    let minhas = get(&igreja, membro, "/api/inscricoes").await;
    assert_eq!(minhas["total"], 1);
    assert_eq!(minhas["items"][0]["inscrito"], true);
    assert_eq!(
        get(&igreja, igreja.admin, "/api/inscricoes").await["total"],
        0
    );
    let detalhe = get(&igreja, igreja.admin, &format!("/api/eventos/{publicado}")).await;
    assert_eq!(detalhe["total_inscritos"], 1);
    assert_eq!(detalhe["inscrito"], false);

    for (id, status) in [(&rascunho, 404), (&passado, 422)] {
        let path = format!("/api/eventos/{id}/inscricao");
        let res = enviar(&igreja, membro, Method::Put, &path, None).await;
        assert_eq!(res.status, status);
    }
    let res = enviar(&igreja, membro, Method::Delete, &inscricao, None).await;
    assert_eq!(res.status, 204);
    assert_eq!(igreja.contar("inscricoes").await, 0);
    enviar(&igreja, membro, Method::Put, &inscricao, None).await;

    // Cancelado continua visível e não recebe inscrição nem edição.
    let cancelamento = format!("/api/eventos/{publicado}/cancelamento");
    let res = enviar(&igreja, igreja.admin, Method::Post, &cancelamento, None).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let res = enviar(&igreja, igreja.admin, Method::Post, &cancelamento, None).await;
    assert_eq!(res.status, 409);
    let detalhe = get(&igreja, membro, &format!("/api/eventos/{publicado}")).await;
    assert_eq!(detalhe["estado"], "CANCELADO");
    let res = enviar(&igreja, membro, Method::Put, &inscricao, None).await;
    assert_eq!(res.status, 422);
    let corpo =
        json!({ "titulo": "Novo", "inicio": "2026-12-22T10:00", "fim": "2026-12-22T11:00" });
    let path = format!("/api/eventos/{publicado}");
    let res = enviar(
        &igreja,
        igreja.admin,
        Method::Put,
        &path,
        Some(corpo.clone()),
    )
    .await;
    assert_eq!(res.status, 409);

    let path = format!("/api/eventos/{rascunho}");
    let res = enviar(&igreja, igreja.admin, Method::Put, &path, Some(corpo)).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let publicacao = format!("{path}/publicacao");
    let res = enviar(&igreja, igreja.admin, Method::Post, &publicacao, None).await;
    assert_eq!(res.status, 204);
    assert_eq!(get(&igreja, membro, &path).await["titulo"], "Novo");
}

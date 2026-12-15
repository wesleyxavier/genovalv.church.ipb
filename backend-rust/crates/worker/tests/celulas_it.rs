//! Células contra um `sqld` real: escopo do líder, participantes e reunião única por data.

mod common;

use common::Igreja;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use serde_json::{Value, json};
use uuid::Uuid;

async fn chamar(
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

fn id_de(res: &HttpResponse) -> Uuid {
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    res.body_json()["id"]
        .as_str()
        .and_then(|v| v.parse().ok())
        .expect("id")
}

fn corpo_celula(lider: Uuid, ativa: bool) -> Value {
    json!({ "nome": "Grupo Vida", "lider_id": lider, "anfitriao_nome": "Casa Exemplo",
            "dia_semana": 3, "horario": "20:00", "ativa": ativa })
}

fn corpo_reuniao(data: &str, presentes: i64) -> Value {
    json!({ "data_reuniao": data, "presentes_qtd": presentes, "oferta_centavos": 500,
            "pedidos_oracao": "Pedido fictício" })
}

#[tokio::test]
async fn lider_participantes_e_reunioes() {
    let igreja = Igreja::nova().await;
    let lider = igreja.membro("LiderCelula", None).await;
    let outro = igreja.membro("LiderCelula", None).await;
    let membro = igreja.membro("Membro", None).await;
    let res = chamar(
        &igreja,
        igreja.admin,
        Method::Post,
        "/api/celulas",
        Some(corpo_celula(lider, true)),
    )
    .await;
    let celula = id_de(&res);
    let base = format!("/api/celulas/{celula}");

    let participante = format!("{base}/membros/{membro}");
    for _ in 0..2 {
        let res = chamar(&igreja, igreja.admin, Method::Put, &participante, None).await;
        assert_eq!(res.status, 204);
    }
    let res = chamar(&igreja, lider, Method::Put, &participante, None).await;
    assert_eq!(res.status, 403);
    let res = chamar(&igreja, lider, Method::Get, &base, None).await;
    assert_eq!(res.body_json()["total_membros"], 1);
    assert_eq!(
        res.body_json()["membros"][0]["membro_id"],
        membro.to_string()
    );

    let res = chamar(&igreja, outro, Method::Get, "/api/celulas", None).await;
    assert_eq!(res.body_json()["items"], json!([]));
    let reunioes = format!("{base}/reunioes");
    let res = chamar(
        &igreja,
        outro,
        Method::Post,
        &reunioes,
        Some(corpo_reuniao("2026-12-09", 3)),
    )
    .await;
    assert_eq!(res.status, 404);

    let registrar = |data: &'static str, presentes| {
        let corpo = corpo_reuniao(data, presentes);
        chamar(&igreja, lider, Method::Post, &reunioes, Some(corpo))
    };
    let primeira = id_de(&registrar("2026-12-02", 5).await);
    id_de(&registrar("2026-12-09", 8).await);
    let repetida = registrar("2026-12-09", 9).await;
    assert_eq!(repetida.body_json()["code"], "ERR_REUNIAO_DUPLICADA");

    let uma = format!("{reunioes}/{primeira}");
    let res = chamar(
        &igreja,
        lider,
        Method::Put,
        &uma,
        Some(corpo_reuniao("2026-12-09", 6)),
    )
    .await;
    assert_eq!(res.status, 409, "data de outra reunião");
    let res = chamar(
        &igreja,
        lider,
        Method::Put,
        &uma,
        Some(corpo_reuniao("2026-12-02", 6)),
    )
    .await;
    assert_eq!(res.status, 204);
    let inexistente = format!("{reunioes}/{}", igreja.id());
    let res = chamar(
        &igreja,
        lider,
        Method::Put,
        &inexistente,
        Some(corpo_reuniao("2026-12-01", 1)),
    )
    .await;
    assert_eq!(res.status, 404);

    let res = chamar(&igreja, lider, Method::Get, &reunioes, None).await;
    assert_eq!(res.body_json()["total"], 2);
    assert_eq!(res.body_json()["items"][1]["presentes_qtd"], 6);
    assert_eq!(igreja.contar("lancamentos_financeiros").await, 0);

    let res = chamar(
        &igreja,
        igreja.admin,
        Method::Put,
        &base,
        Some(corpo_celula(lider, false)),
    )
    .await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let res = registrar("2026-12-11", 1).await;
    assert_eq!(res.body_json()["code"], "ERR_CELULA_INATIVA");

    let estranho = Igreja::nova().await;
    let res = chamar(&estranho, estranho.admin, Method::Get, &base, None).await;
    assert_eq!(res.status, 404, "outra igreja");
    let res = chamar(
        &estranho,
        estranho.admin,
        Method::Post,
        "/api/celulas",
        Some(corpo_celula(lider, true)),
    )
    .await;
    assert_eq!(res.status, 422, "líder de outra igreja");
}

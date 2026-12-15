//! Escalas contra um `sqld` real: sobreposição, concorrência, substituição e escopo do líder.

mod common;

use common::Igreja;
use genova_core::application::ports::Stmt;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use serde_json::{Value, json};
use uuid::Uuid;

/// Domingo futuro em relação ao relógio fixo dos testes (2026-12-14).
const DOMINGO: &str = "2026-12-20";

async fn chamar(
    igreja: &Igreja,
    quem: Uuid,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> HttpResponse {
    let (caminho, query) = path.split_once('?').unwrap_or((path, ""));
    let mut req =
        HttpRequest::new(method, caminho).header_value("x-dev-user-id", &quem.to_string());
    if let Some((nome, valor)) = query.split_once('=') {
        req = req.query_value(nome, valor);
    }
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

async fn culto(igreja: &Igreja, titulo: &str, data: &str, inicio: &str, fim: &str) -> Uuid {
    let corpo = json!({ "titulo": titulo, "data_culto": data, "horario_inicio": inicio, "horario_fim": fim });
    id_de(
        &chamar(
            igreja,
            igreja.admin,
            Method::Post,
            "/api/cultos",
            Some(corpo),
        )
        .await,
    )
}

async fn escalar(
    igreja: &Igreja,
    quem: Uuid,
    culto: Uuid,
    ministerio: &str,
    pessoa: Uuid,
) -> HttpResponse {
    let corpo = json!({ "ministerio": ministerio, "funcao": "Apoio", "membro_id": pessoa });
    let path = format!("/api/cultos/{culto}/escalas");
    chamar(igreja, quem, Method::Post, &path, Some(corpo)).await
}

async fn substituir(igreja: &Igreja, item: Uuid, pessoa: Uuid) -> HttpResponse {
    let path = format!("/api/escalas/{item}/substituicao");
    let corpo = json!({ "membro_id": pessoa });
    chamar(igreja, igreja.admin, Method::Post, &path, Some(corpo)).await
}

async fn ver(igreja: &Igreja, culto: Uuid) -> Value {
    let path = format!("/api/cultos/{culto}/escalas");
    chamar(igreja, igreja.admin, Method::Get, &path, None)
        .await
        .body_json()
}

#[tokio::test]
async fn bloqueia_sobreposicao_aceita_adjacente_e_protege_o_culto() {
    let igreja = Igreja::nova().await;
    let pessoa = igreja.membro("Membro", None).await;
    let manha = culto(&igreja, "Manhã", DOMINGO, "09:00", "11:00").await;
    let cruzado = culto(&igreja, "Cruzado", DOMINGO, "10:00", "12:00").await;
    let depois = culto(&igreja, "Depois", DOMINGO, "11:00", "12:00").await;
    let outro_dia = culto(&igreja, "Outro dia", "2026-12-27", "09:00", "11:00").await;

    let item = id_de(&escalar(&igreja, igreja.admin, manha, "Louvor", pessoa).await);
    let mesmo = escalar(&igreja, igreja.admin, manha, "Recepção", pessoa).await;
    assert_eq!(mesmo.status, 409);
    assert_eq!(mesmo.body_json()["params"]["ministerio"], "Louvor");
    let res = escalar(&igreja, igreja.admin, cruzado, "Som", pessoa).await;
    assert_eq!(res.body_json()["code"], "ERR_CONFLITO_ESCALA");
    assert_eq!(res.body_json()["params"]["culto"], "Manhã");
    id_de(&escalar(&igreja, igreja.admin, depois, "Som", pessoa).await);
    id_de(&escalar(&igreja, igreja.admin, outro_dia, "Som", pessoa).await);

    // Mudar o horário não pode criar a sobreposição.
    let path = format!("/api/cultos/{depois}");
    let corpo = json!({ "titulo": "Depois", "data_culto": DOMINGO, "horario_inicio": "10:30", "horario_fim": "12:00" });
    let res = chamar(&igreja, igreja.admin, Method::Put, &path, Some(corpo)).await;
    assert_eq!(res.status, 409, "{:?}", res.body_json());
    assert_eq!(ver(&igreja, depois).await["horario_inicio"], "11:00");
    let corpo = json!({ "titulo": "Depois", "data_culto": DOMINGO, "horario_inicio": "11:30", "horario_fim": "13:00" });
    let res = chamar(&igreja, igreja.admin, Method::Put, &path, Some(corpo)).await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());

    let manha_path = format!("/api/cultos/{manha}");
    let res = chamar(&igreja, igreja.admin, Method::Delete, &manha_path, None).await;
    assert_eq!(res.body_json()["code"], "ERR_CULTO_COM_ESCALA");
    let item_path = format!("/api/escalas/{item}");
    let res = chamar(&igreja, igreja.admin, Method::Delete, &item_path, None).await;
    assert_eq!(res.status, 204);
    let res = chamar(&igreja, igreja.admin, Method::Delete, &manha_path, None).await;
    assert_eq!(res.status, 204);

    let inativo = igreja.membro("Membro", None).await;
    igreja
        .exec(Stmt::new("UPDATE membros SET ativo = 0 WHERE id = ?").bind(inativo))
        .await;
    let res = escalar(&igreja, igreja.admin, cruzado, "Som", inativo).await;
    assert_eq!(res.body_json()["code"], "ERR_ESCALADO_INVALIDO");
}

#[tokio::test]
async fn escalacoes_concorrentes_gravam_somente_uma() {
    let igreja = Igreja::nova().await;
    let pessoa = igreja.membro("Membro", None).await;
    let um = culto(&igreja, "Culto um", DOMINGO, "09:00", "11:00").await;
    let dois = culto(&igreja, "Culto dois", DOMINGO, "10:00", "12:00").await;
    let (a, b) = tokio::join!(
        escalar(&igreja, igreja.admin, um, "Louvor", pessoa),
        escalar(&igreja, igreja.admin, dois, "Som", pessoa),
    );
    let mut status = [a.status, b.status];
    status.sort_unstable();
    assert_eq!(status, [201, 409]);
    assert_eq!(igreja.contar("escalas_itens").await, 1);
}

#[tokio::test]
async fn substituicao_confirmacao_e_pacote_offline() {
    let igreja = Igreja::nova().await;
    let [a, b, c] = [
        igreja.membro("Membro", None).await,
        igreja.membro("Membro", None).await,
        igreja.membro("Membro", None).await,
    ];
    let noite = culto(&igreja, "Noite", DOMINGO, "19:00", "20:30").await;
    let oracao = culto(&igreja, "Oração", DOMINGO, "20:00", "21:00").await;
    let item = id_de(&escalar(&igreja, igreja.admin, noite, "Louvor", a).await);
    id_de(&escalar(&igreja, igreja.admin, oracao, "Som", c).await);

    let path = format!("/api/escalas/{item}");
    let corpo = json!({ "confirmado": true });
    let res = chamar(&igreja, igreja.admin, Method::Put, &path, Some(corpo)).await;
    assert_eq!(res.status, 204);
    assert_eq!(ver(&igreja, noite).await["itens"][0]["confirmado"], true);

    let res = substituir(&igreja, item, c).await;
    assert_eq!(res.status, 409, "{:?}", res.body_json());
    let atual = ver(&igreja, noite).await;
    assert_eq!(atual["itens"][0]["membro_id"], a.to_string());
    assert_eq!(substituir(&igreja, item, b).await.status, 204);
    let atual = ver(&igreja, noite).await;
    assert_eq!(atual["itens"][0]["membro_id"], b.to_string());
    assert_eq!(atual["itens"][0]["confirmado"], false);

    let membro = igreja.membro("Membro", None).await;
    let res = chamar(
        &igreja,
        membro,
        Method::Get,
        "/api/escalas/offline-pacote",
        None,
    )
    .await;
    let pacote = res.body_json();
    assert_eq!(pacote["cultos"].as_array().map(Vec::len), Some(2));
    let texto = pacote.to_string();
    assert!(!texto.contains("cpf") && !texto.contains("telefone") && !texto.contains('@'));

    culto(&igreja, "Passado", "2026-12-06", "09:00", "10:00").await;
    let res = chamar(
        &igreja,
        membro,
        Method::Get,
        "/api/cultos?periodo=anteriores",
        None,
    )
    .await;
    assert_eq!(res.body_json()["total"], 1);
    let res = chamar(&igreja, membro, Method::Get, "/api/cultos", None).await;
    assert_eq!(res.body_json()["total"], 2);

    let estranho = Igreja::nova().await;
    let path = format!("/api/cultos/{noite}/escalas");
    let res = chamar(&estranho, estranho.admin, Method::Get, &path, None).await;
    assert_eq!(res.status, 404, "outra igreja");
    let res = substituir(&estranho, item, estranho.admin).await;
    assert_eq!(res.status, 404);
}

#[tokio::test]
async fn lider_gere_somente_o_proprio_ministerio() {
    let igreja = Igreja::nova().await;
    let lider = igreja.membro("LiderMinisterio", None).await;
    let musico = igreja.membro("Membro", None).await;
    let fora = igreja.membro("Membro", None).await;
    for (papel, pessoa) in [("lideres", lider), ("membros", musico), ("membros", musico)] {
        let path = format!("/api/ministerios/M%C3%BAsica/{papel}/{pessoa}");
        let res = chamar(&igreja, igreja.admin, Method::Put, &path, None).await;
        assert_eq!(res.status, 204, "{:?}", res.body_json());
    }
    assert_eq!(igreja.contar("ministerio_membros").await, 1);

    let noite = culto(&igreja, "Noite", DOMINGO, "19:00", "20:30").await;
    let item = id_de(&escalar(&igreja, lider, noite, "Música", musico).await);
    assert_eq!(
        escalar(&igreja, lider, noite, "Som", fora).await.status,
        403
    );
    let alheio = id_de(&escalar(&igreja, igreja.admin, noite, "Som", fora).await);
    let path = format!("/api/escalas/{alheio}");
    let res = chamar(&igreja, lider, Method::Delete, &path, None).await;
    assert_eq!(res.status, 404);

    // A equipe do líder aparece primeiro; quem já está no horário vem marcado.
    let path = format!("/api/cultos/{noite}/candidatos?ministerio=Música");
    let res = chamar(&igreja, lider, Method::Get, &path, None).await;
    let itens = res.body_json()["items"].as_array().cloned().expect("lista");
    assert_eq!(itens.len(), 2, "líder e equipe");
    assert_eq!(itens[0]["membro_id"], musico.to_string());
    assert_eq!(itens[0]["ocupado"], "Música");
    let res = chamar(&igreja, igreja.admin, Method::Get, &path, None).await;
    assert_eq!(res.body_json()["items"].as_array().map(Vec::len), Some(4));

    let res = chamar(&igreja, lider, Method::Get, "/api/ministerios", None).await;
    let ministerios = res.body_json()["items"].as_array().cloned().expect("lista");
    assert_eq!(ministerios.len(), 1);
    assert_eq!(ministerios[0]["nome"], "Música");
    let res = chamar(&igreja, igreja.admin, Method::Get, "/api/ministerios", None).await;
    assert_eq!(res.body_json()["items"].as_array().map(Vec::len), Some(2));

    let item_path = format!("/api/escalas/{item}");
    let corpo = json!({ "confirmado": true, "funcao": "Teclado" });
    let res = chamar(&igreja, lider, Method::Put, &item_path, Some(corpo)).await;
    assert_eq!(res.status, 204);

    let path = format!("/api/ministerios/M%C3%BAsica/lideres/{lider}");
    let res = chamar(&igreja, igreja.admin, Method::Delete, &path, None).await;
    assert_eq!(res.status, 204);
    let res = chamar(&igreja, lider, Method::Delete, &item_path, None).await;
    assert_eq!(res.status, 404, "deixou de liderar");
}

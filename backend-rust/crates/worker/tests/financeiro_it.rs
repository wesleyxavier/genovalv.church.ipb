//! Financeiro contra um `sqld` real: triggers, mês fechado, estorno único, confirmação única
//! da oferta, totais do fechamento e comprovante por URL assinada.

mod common;

use chrono::Duration;
use common::{AT, Igreja};
use genova_core::application::financeiro::rotina_diaria;
use genova_core::application::ports::{DbError, Stmt};
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

struct Fundos {
    geral: Uuid,
    missoes: Uuid,
}

/// As igrejas de teste não vêm com os fundos do seed.
async fn fundos(igreja: &Igreja) -> Fundos {
    let ids = (igreja.id(), igreja.id());
    for (id, codigo, base) in [(ids.0, "GERAL", 0), (ids.1, "MISSOES", 1)] {
        igreja
            .exec(
                Stmt::new(
                    "INSERT INTO fundos (id, church_id, codigo, nome, compoe_base_missoes) \
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(id)
                .bind(igreja.church_id)
                .bind(codigo)
                .bind(codigo)
                .bind(i64::from(base)),
            )
            .await;
    }
    Fundos {
        geral: ids.0,
        missoes: ids.1,
    }
}

async fn chamar(
    igreja: &Igreja,
    quem: Uuid,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> HttpResponse {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let mut req = HttpRequest::new(method, path)
        .header_value("x-dev-user-id", &quem.to_string())
        .header_value("idempotency-key", &igreja.id().to_string());
    for (nome, valor) in query.split('&').filter_map(|p| p.split_once('=')) {
        req = req.query_value(nome, valor);
    }
    if let Some(body) = body {
        req = req.json_body(&body);
    }
    igreja.enviar(req).await
}

async fn admin(igreja: &Igreja, method: Method, path: &str, body: Option<Value>) -> HttpResponse {
    chamar(igreja, igreja.admin, method, path, body).await
}

fn id_de(res: &HttpResponse) -> Uuid {
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    res.body_json()["id"]
        .as_str()
        .and_then(|v| v.parse().ok())
        .expect("id")
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn corpo(tipo: &str, fundo: Uuid, valor: i64, competencia: &str) -> Value {
    json!({ "tipo": tipo, "fundo_id": fundo, "categoria": "OFERTA", "descricao": "Lançamento fictício",
            "valor_centavos": valor, "competencia": competencia })
}

const LANCAMENTOS: &str = "/api/financeiro/lancamentos";
const FECHAMENTOS: &str = "/api/financeiro/fechamentos";

async fn lancar(igreja: &Igreja, corpo: Value) -> HttpResponse {
    admin(igreja, Method::Post, LANCAMENTOS, Some(corpo)).await
}

async fn balancete(igreja: &Igreja, competencia: &str) -> Value {
    let path = format!("/api/financeiro/balancete?competencia={competencia}");
    admin(igreja, Method::Get, &path, None).await.body_json()
}

#[tokio::test]
async fn imutabilidade_estorno_fechamento_e_missoes() {
    let igreja = Igreja::nova().await;
    let f = fundos(&igreja).await;
    let tesouraria = igreja.membro("Tesouraria", None).await;
    let secretaria = igreja.membro("Secretaria", None).await;

    let compromisso = json!({ "missionario_nome": "Missionário Exemplo", "campo_missionario": "Campo Exemplo",
                              "valor_mensal_centavos": 300_000 });
    let res = admin(
        &igreja,
        Method::Post,
        "/api/financeiro/compromissos",
        Some(compromisso.clone()),
    )
    .await;
    let compromisso_id = id_de(&res);

    let entrada = id_de(&lancar(&igreja, corpo("ENTRADA", f.missoes, 260_000, "2026-11")).await);
    let extra = id_de(&lancar(&igreja, corpo("ENTRADA", f.missoes, 40_000, "2026-11")).await);
    id_de(&lancar(&igreja, corpo("ENTRADA", f.geral, 100_000, "2026-10")).await);
    let saida = id_de(&lancar(&igreja, corpo("SAIDA", f.geral, 30_000, "2026-11")).await);
    let mut saldo_inicial = corpo("ENTRADA", f.missoes, 7_000, "2026-11");
    saldo_inicial["categoria"] = json!("SALDO_INICIAL");
    id_de(&lancar(&igreja, saldo_inicial).await);

    // A idempotência devolve o mesmo lançamento em reenvio.
    let chave = igreja.id().to_string();
    let reenviar = || {
        let req = igreja
            .como_admin(Method::Post, LANCAMENTOS)
            .header_value("idempotency-key", &chave)
            .json_body(&corpo("ENTRADA", f.geral, 500, "2026-11"));
        igreja.enviar(req)
    };
    let primeiro = id_de(&reenviar().await);
    assert_eq!(id_de(&reenviar().await), primeiro);

    for sql in [
        "UPDATE lancamentos_financeiros SET valor_centavos = 1 WHERE id = ?",
        "DELETE FROM lancamentos_financeiros WHERE id = ?",
    ] {
        let erro = igreja
            .state
            .db
            .query(Stmt::new(sql).bind(entrada))
            .await
            .expect_err("imutável");
        assert!(matches!(erro, DbError::Trigger(m) if m.contains("ERR_LANCAMENTO_IMUTAVEL")));
    }

    let fundo_alheio = lancar(&igreja, corpo("ENTRADA", igreja.id(), 1, "2026-11")).await;
    assert_eq!(fundo_alheio.status, 422);
    let mut contribuinte = corpo("ENTRADA", f.geral, 1, "2026-11");
    contribuinte["membro_id"] = json!(igreja.id());
    assert_eq!(lancar(&igreja, contribuinte).await.status, 422);
    let res = chamar(
        &igreja,
        secretaria,
        Method::Post,
        LANCAMENTOS,
        Some(corpo("ENTRADA", f.geral, 1, "2026-11")),
    )
    .await;
    assert_eq!(res.status, 403);

    // Estorno concorrente: somente um vence.
    let path = format!("{LANCAMENTOS}/{extra}/estorno");
    let estorno = |competencia: &str| json!({ "justificativa": "Lançado em duplicidade", "competencia": competencia });
    let (a, b) = tokio::join!(
        admin(&igreja, Method::Post, &path, Some(estorno("2026-11"))),
        admin(&igreja, Method::Post, &path, Some(estorno("2026-11"))),
    );
    let mut status = [a.status, b.status];
    status.sort_unstable();
    assert_eq!(status, [201, 409]);
    let do_estorno = id_de(if a.status == 201 { &a } else { &b });
    let res = admin(
        &igreja,
        Method::Post,
        &format!("{LANCAMENTOS}/{do_estorno}/estorno"),
        Some(estorno("2026-11")),
    )
    .await;
    assert_eq!(codigo(&res), "ERR_ESTORNO_DE_ESTORNO");

    let aberto = balancete(&igreja, "2026-11").await;
    assert_eq!(aberto["entradas_centavos"], 267_500);
    assert_eq!(aberto["saidas_centavos"], 30_000);
    assert_eq!(aberto["saldo_anterior_centavos"], 100_000);
    assert_eq!(aberto["saldo_final_centavos"], 337_500);
    assert_eq!(aberto["missoes"]["arrecadado_centavos"], 260_000);
    assert_eq!(
        aberto["missoes"]["complemento_caixa_geral_centavos"],
        40_000
    );
    assert_eq!(aberto["fundos"][0]["codigo"], "GERAL");
    assert_eq!(aberto["fundos"][1]["estornos_centavos"], -40_000);

    let fechar = |quem| {
        chamar(
            &igreja,
            quem,
            Method::Post,
            FECHAMENTOS,
            Some(json!({ "competencia": "2026-11" })),
        )
    };
    assert_eq!(fechar(secretaria).await.status, 403);
    assert_eq!(fechar(tesouraria).await.status, 201);
    assert_eq!(
        codigo(&fechar(tesouraria).await),
        "ERR_COMPETENCIA_JA_FECHADA"
    );

    for tipo in ["ENTRADA", "SAIDA"] {
        let res = lancar(&igreja, corpo(tipo, f.geral, 100, "2026-11")).await;
        assert_eq!(
            (res.status, codigo(&res).as_str()),
            (409, "ERR_COMPETENCIA_FECHADA")
        );
    }
    let path = format!("{LANCAMENTOS}/{saida}/estorno");
    let res = admin(&igreja, Method::Post, &path, Some(estorno("2026-11"))).await;
    assert_eq!(codigo(&res), "ERR_COMPETENCIA_FECHADA");
    // O estorno vai para o mês aberto e não altera o fechamento.
    let res = admin(
        &igreja,
        Method::Post,
        &path,
        Some(json!({ "justificativa": "Pagamento devolvido" })),
    )
    .await;
    id_de(&res);
    let dezembro = balancete(&igreja, "2026-12").await;
    assert_eq!(dezembro["saidas_centavos"], -30_000);

    // Compromisso alterado muda somente os meses abertos.
    let mut novo = compromisso;
    novo["valor_mensal_centavos"] = json!(500_000);
    let path = format!("/api/financeiro/compromissos/{compromisso_id}");
    let res = admin(&igreja, Method::Put, &path, Some(novo)).await;
    assert_eq!(res.status, 204);
    let fechado = balancete(&igreja, "2026-11").await;
    assert_eq!(fechado["missoes"]["total_compromissos_centavos"], 300_000);
    assert_eq!(fechado["fechamento"]["total_entradas_centavos"], 267_500);
    assert_eq!(fechado["fechamento"]["total_saidas_centavos"], 30_000);
    assert_eq!(
        fechado["fechamento"]["complemento_caixa_missoes_centavos"],
        40_000
    );
    let dezembro = balancete(&igreja, "2026-12").await;
    assert_eq!(dezembro["missoes"]["total_compromissos_centavos"], 500_000);

    let lista = admin(
        &igreja,
        Method::Get,
        &format!("{LANCAMENTOS}?competencia=2026-11&tipo=ESTORNO"),
        None,
    )
    .await
    .body_json();
    assert_eq!(lista["total"], 1);
    assert_eq!(lista["items"][0]["tipo_original"], "ENTRADA");
    assert_eq!(lista["items"][0]["estorno_de"], extra.to_string());

    // Mês sem movimento fecha com zeros.
    let res = admin(
        &igreja,
        Method::Post,
        FECHAMENTOS,
        Some(json!({ "competencia": "2026-01" })),
    )
    .await;
    assert_eq!(res.status, 201);
    let lista = admin(&igreja, Method::Get, FECHAMENTOS, None).await;
    assert_eq!(lista.body_json()["items"][1]["total_entradas_centavos"], 0);

    let estranho = Igreja::nova().await;
    let res = admin(
        &estranho,
        Method::Post,
        &format!("{LANCAMENTOS}/{entrada}/estorno"),
        Some(estorno("2026-12")),
    )
    .await;
    assert_eq!(res.status, 404, "outra igreja");
}

/// Chamada com oferta registrada pela própria API da EBD.
async fn oferta_pendente(igreja: &Igreja, valor: i64) -> Uuid {
    let classe = igreja.id();
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO ebd_classes (id, church_id, nome, professor_id, created_at, updated_at) \
                 VALUES (?, ?, 'Adultos', ?, ?, ?)",
            )
            .bind(classe)
            .bind(igreja.church_id)
            .bind(igreja.admin)
            .bind(AT)
            .bind(AT),
        )
        .await;
    let chamada = json!({ "oferta_centavos": { "valor": valor, "updated_at": "2026-12-13T12:00:00.000Z" },
                          "presencas": [] });
    let path = format!("/api/ebd/classes/{classe}/chamadas/2026-12-13");
    let res = admin(igreja, Method::Put, &path, Some(chamada)).await;
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    let lista = admin(igreja, Method::Get, "/api/financeiro/ofertas-ebd", None).await;
    lista.body_json()["items"][0]["id"]
        .as_str()
        .and_then(|v| v.parse().ok())
        .expect("oferta")
}

#[tokio::test]
async fn oferta_confirmada_uma_unica_vez() {
    let igreja = Igreja::nova().await;
    let _ = fundos(&igreja).await;
    let oferta = oferta_pendente(&igreja, 3_500).await;
    let path = format!("/api/financeiro/ofertas-ebd/{oferta}/confirmacao");
    let confirmar = |valor: i64| {
        admin(
            &igreja,
            Method::Post,
            &path,
            Some(json!({ "valor_centavos": valor })),
        )
    };
    assert_eq!(codigo(&confirmar(1).await), "ERR_OFERTA_ALTERADA");

    // Mês atual fechado: nada é gravado e a oferta continua pendente.
    let fechada = Igreja::nova().await;
    let _ = fundos(&fechada).await;
    let pendente = oferta_pendente(&fechada, 100).await;
    let res = admin(
        &fechada,
        Method::Post,
        FECHAMENTOS,
        Some(json!({ "competencia": "2026-12" })),
    )
    .await;
    assert_eq!(res.status, 201);
    let res = admin(
        &fechada,
        Method::Post,
        &format!("/api/financeiro/ofertas-ebd/{pendente}/confirmacao"),
        Some(json!({ "valor_centavos": 100 })),
    )
    .await;
    assert_eq!(codigo(&res), "ERR_COMPETENCIA_FECHADA");
    assert_eq!(fechada.contar("lancamentos_financeiros").await, 0);
    let lista = admin(&fechada, Method::Get, "/api/financeiro/ofertas-ebd", None).await;
    assert_eq!(lista.body_json()["items"][0]["valor_centavos"], 100);

    let (a, b) = tokio::join!(confirmar(3_500), confirmar(3_500));
    let mut status = [a.status, b.status];
    status.sort_unstable();
    assert_eq!(status, [201, 409]);
    assert_eq!(igreja.contar("lancamentos_financeiros").await, 1);
    assert_eq!(codigo(&confirmar(3_500).await), "ERR_OFERTA_JA_CONFIRMADA");
    let lista = admin(&igreja, Method::Get, LANCAMENTOS, None)
        .await
        .body_json();
    assert_eq!(lista["items"][0]["categoria"], "OFERTA_EBD");
    assert_eq!(
        lista["items"][0]["descricao"],
        "Oferta EBD - Adultos - 13/12/2026"
    );
    let res = admin(&igreja, Method::Get, "/api/financeiro/ofertas-ebd", None).await;
    assert_eq!(res.body_json()["items"], json!([]));
}

/// Converte a URL assinada em requisição, como o worker faz.
fn assinada(method: Method, url: &str) -> HttpRequest {
    let (path, query) = url.split_once('?').expect("query");
    let mut req = HttpRequest::new(method, path);
    for (nome, valor) in query.split('&').filter_map(|p| p.split_once('=')) {
        req = req.query_value(nome, &valor.replace("%2F", "/"));
    }
    req
}

#[tokio::test]
async fn comprovante_por_url_assinada_e_limpeza_de_orfaos() {
    let mut igreja = Igreja::nova().await;
    // A rotina diária usa a igreja configurada.
    igreja.state.config.church_id = igreja.church_id;
    let f = fundos(&igreja).await;
    let pedido = json!({ "content_type": "application/pdf", "tamanho_bytes": 4 });
    let enviar_arquivo = || async {
        let res = admin(
            &igreja,
            Method::Post,
            "/api/financeiro/comprovantes/url-upload",
            Some(pedido.clone()),
        )
        .await;
        let corpo = res.body_json();
        let url = corpo["url"].as_str().expect("url").to_string();
        let mut req = assinada(Method::Put, &url).header_value("content-type", "application/pdf");
        req.body = b"%PDF".to_vec();
        assert_eq!(igreja.enviar(req).await.status, 204);
        (corpo["key"].as_str().expect("key").to_string(), url)
    };
    let (usado, url) = enviar_arquivo().await;
    let (orfao, _) = enviar_arquivo().await;

    let hash: String = Sha256::digest(b"%PDF")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut lancamento = corpo("SAIDA", f.geral, 900, "2026-12");
    lancamento["comprovante_key"] = json!(usado);
    lancamento["comprovante_sha256"] = json!(hash);
    let id = id_de(&lancar(&igreja, lancamento).await);
    let res = admin(
        &igreja,
        Method::Get,
        &format!("{LANCAMENTOS}/{id}/comprovante"),
        None,
    )
    .await;
    let download = res.body_json()["url"].as_str().expect("url").to_string();
    let res = igreja.enviar(assinada(Method::Get, &download)).await;
    assert_eq!((res.status, res.body.as_slice()), (200, &b"%PDF"[..]));

    igreja.fakes.clock.advance(Duration::seconds(301));
    for (method, url) in [(Method::Get, &download), (Method::Put, &url)] {
        assert_eq!(igreja.enviar(assinada(method, url)).await.status, 403);
    }

    igreja.fakes.clock.advance(Duration::hours(25));
    assert_eq!(rotina_diaria(&igreja.state).await.expect("rotina"), 1);
    let restantes = igreja.fakes.storage.objetos.borrow();
    assert!(restantes.contains_key(&usado) && !restantes.contains_key(&orfao));
}

//! Importação contra um `sqld` real: atomicidade, reenvio, dedupe por CPF e saldo único.

mod common;

use common::Igreja;
use genova_core::application::ports::Stmt;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use serde_json::{Value, json};
use uuid::Uuid;

async fn enviar(igreja: &Igreja, quem: Uuid, corpo: Value) -> HttpResponse {
    let req = HttpRequest::new(Method::Post, "/api/importacao/lote")
        .header_value("x-dev-user-id", &quem.to_string())
        .header_value("idempotency-key", &igreja.id().to_string())
        .json_body(&corpo);
    igreja.enviar(req).await
}

fn corpo(import: Uuid, seq: i64, tipo: &str, registros: Value) -> Value {
    json!({ "import_id": import, "lote_seq": seq, "tipo": tipo, "registros": registros })
}

fn membro(linha: i64, cpf: Option<&str>) -> Value {
    json!({ "linha": linha, "nome_completo": format!("Pessoa Importada {linha}"), "cpf": cpf,
            "perfil": "Admin", "consentimento_em": "2020-05-10" })
}

fn saldo(linha: i64, competencia: &str, valor: i64) -> Value {
    json!({ "linha": linha, "fundo": "GERAL", "competencia": competencia, "valor_centavos": valor })
}

fn contagens(res: &HttpResponse) -> (i64, i64) {
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    let n = |c: &str| res.body_json()[c].as_i64().unwrap_or(-1);
    (n("inseridos"), n("ignorados"))
}

fn erro(res: &HttpResponse) -> (u16, String) {
    let code = res.body_json()["code"].as_str().unwrap_or_default().into();
    (res.status, code)
}

#[tokio::test]
async fn membros_em_lote_atomico_idempotente_e_sem_cpf_repetido() {
    let igreja = Igreja::nova().await;
    let existente = "00000001830";
    igreja.membro("Membro", Some(existente)).await;
    let antes = igreja.contar("membros").await;
    let import = igreja.id();

    // Uma linha inválida: nada é gravado.
    let ruim = json!([membro(2, None), { "linha": 3, "nome_completo": "Pessoa Sem Termo" }]);
    let res = enviar(&igreja, igreja.admin, corpo(import, 1, "MEMBROS", ruim)).await;
    assert_eq!(erro(&res), (422, "ERR_LOTE_INVALIDO".into()));
    assert_eq!(igreja.contar("membros").await, antes);
    assert_eq!(igreja.contar("importacao_lotes").await, 0);

    let registros = json!([
        membro(2, None),
        membro(3, Some(existente)),
        membro(4, Some("00000002720"))
    ]);
    let pedido = corpo(import, 1, "MEMBROS", registros);
    let res = enviar(&igreja, igreja.admin, pedido.clone()).await;
    assert_eq!(contagens(&res), (2, 1));
    let reenvio = enviar(&igreja, igreja.admin, pedido).await;
    assert_eq!(contagens(&reenvio), (2, 1));
    assert_eq!(igreja.contar("membros").await, antes + 2);

    let outro = corpo(import, 1, "MEMBROS", json!([membro(2, None)]));
    let res = enviar(&igreja, igreja.admin, outro).await;
    assert_eq!(erro(&res), (422, "ERR_LOTE_DIVERGENTE".into()));
    assert_eq!(igreja.contar("membros").await, antes + 2);

    let admins = igreja
        .state
        .db
        .query(
            Stmt::new("SELECT COUNT(*) AS n FROM membros WHERE church_id = ? AND perfil = 'Admin'")
                .bind(igreja.church_id),
        )
        .await
        .expect("consulta");
    assert_eq!(admins.rows[0].int("n").expect("n"), 1);

    let tesouraria = igreja.membro("Tesouraria", None).await;
    let res = enviar(
        &igreja,
        tesouraria,
        corpo(import, 2, "MEMBROS", json!([membro(5, None)])),
    )
    .await;
    assert_eq!(erro(&res), (403, "ERR_ACESSO_NEGADO".into()));
}

#[tokio::test]
async fn saldos_unicos_por_fundo_e_competencia() {
    let igreja = Igreja::nova().await;
    let fundo = igreja.id();
    igreja
        .exec(
            Stmt::new("INSERT INTO fundos (id, church_id, codigo, nome) VALUES (?, ?, 'GERAL', 'Fundo Geral')")
                .bind(fundo)
                .bind(igreja.church_id),
        )
        .await;
    let tesouraria = igreja.membro("Tesouraria", None).await;
    let import = igreja.id();

    let primeiro = corpo(import, 1, "SALDOS", json!([saldo(2, "2026-10", 150_000)]));
    assert_eq!(
        contagens(&enviar(&igreja, tesouraria, primeiro.clone()).await),
        (1, 0)
    );
    assert_eq!(
        contagens(&enviar(&igreja, tesouraria, primeiro).await),
        (1, 0)
    );

    // A segunda linha repete um saldo: a primeira também não é gravada.
    let novo = igreja.id();
    let registros = json!([saldo(2, "2026-11", 1000), saldo(3, "2026-10", 2000)]);
    let res = enviar(&igreja, tesouraria, corpo(novo, 1, "SALDOS", registros)).await;
    assert_eq!(erro(&res), (409, "ERR_SALDO_JA_INFORMADO".into()));
    assert_eq!(res.body_json()["params"]["linha"], 3);
    assert_eq!(igreja.contar("lancamentos_financeiros").await, 1);
    assert_eq!(igreja.contar("importacao_lotes").await, 1);

    igreja
        .exec(
            Stmt::new(
                "INSERT INTO fechamentos_mensais (church_id, competencia, total_entradas_centavos, \
                 total_saidas_centavos, repasse_missoes_total_centavos, complemento_caixa_missoes_centavos, \
                 fechado_por, fechado_em) VALUES (?, '2026-09', 0, 0, 0, 0, ?, ?)",
            )
            .bind(igreja.church_id)
            .bind(igreja.admin)
            .bind(common::AT),
        )
        .await;
    let fechado = corpo(igreja.id(), 1, "SALDOS", json!([saldo(2, "2026-09", 500)]));
    let res = enviar(&igreja, tesouraria, fechado).await;
    assert_eq!(erro(&res), (409, "ERR_COMPETENCIA_FECHADA".into()));
    assert_eq!(igreja.contar("lancamentos_financeiros").await, 1);

    let secretaria = igreja.membro("Secretaria", None).await;
    let res = enviar(
        &igreja,
        secretaria,
        corpo(igreja.id(), 1, "SALDOS", json!([saldo(2, "2026-08", 1)])),
    )
    .await;
    assert_eq!(erro(&res), (403, "ERR_ACESSO_NEGADO".into()));
}

//! Importação de legado: envelope do lote, validação por linha, RBAC por tipo, reenvio e
//! tradução das falhas da transação.

use futures_executor::block_on;
use genova_core::application::ports::{DbError, DbValue, Row};
use genova_core::domain::importacao::TipoImportacao;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{CallKind, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const IMPORT: &str = "01930000-0000-7000-8000-000000000a01";
const CHAVE: &str = "01930000-0000-7000-8000-000000000901";
const FUNDO: &str = "01930000-0000-7000-8000-000000000003";

/// Fila: autenticação e reserva da chave de idempotência.
fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", DbValue::Null),
    ])]);
    f.db.push(vec![affected(0), affected(1)]);
    f
}

fn enviar(f: &Fakes, perfil: &str, body: &Value) -> HttpResponse {
    let req = HttpRequest::new(Method::Post, "/api/importacao/lote")
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil)
        .header_value("idempotency-key", CHAVE)
        .json_body(body);
    block_on(App::new(f.state.clone()).handle(req))
}

fn corpo(tipo: &str, registros: Value) -> Value {
    json!({ "import_id": IMPORT, "lote_seq": 1, "tipo": tipo, "registros": registros })
}

fn membro(linha: i64, cpf: &str) -> Value {
    json!({ "linha": linha, "nome_completo": "Pessoa Fictícia", "cpf": cpf,
            "perfil": "Admin", "consentimento_em": "2020-05-10" })
}

fn saldo(linha: i64, fundo: &str, competencia: &str, valor: i64) -> Value {
    json!({ "linha": linha, "fundo": fundo, "competencia": competencia, "valor_centavos": valor })
}

fn hash(tipo: &str, registros: &Value) -> String {
    Sha256::digest(json!([tipo, registros]).to_string().as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn lote_row(hash: &str, inseridos: i64, ignorados: i64) -> Row {
    row(&[
        ("request_hash", hash.into()),
        ("lote_seq", DbValue::Integer(1)),
        ("inseridos", DbValue::Integer(inseridos)),
        ("ignorados", DbValue::Integer(ignorados)),
    ])
}

fn fundo_row() -> Row {
    row(&[
        ("id", FUNDO.into()),
        ("codigo", "GERAL".into()),
        ("nome", "Fundo Geral".into()),
    ])
}

/// Resposta de uma transação de `n` escritas seguida do registro e da leitura do lote.
fn gravado(f: &Fakes, n: usize, inseridos: i64, ignorados: i64) {
    let mut resultados = vec![affected(1); n + 1];
    resultados.push(rows(vec![lote_row("x", inseridos, ignorados)]));
    f.db.push(resultados);
}

fn codigos(res: &HttpResponse) -> Vec<(String, i64)> {
    res.body_json()["fields"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            (
                c["code"].as_str().unwrap_or_default().to_string(),
                c["params"]["linha"].as_i64().unwrap_or_default(),
            )
        })
        .collect()
}

fn erro(res: &HttpResponse) -> (u16, String) {
    let code = res.body_json()["code"].as_str().unwrap_or_default().into();
    (res.status, code)
}

fn transacoes(f: &Fakes) -> usize {
    f.db.calls
        .borrow()
        .iter()
        .filter(|c| c.kind == CallKind::Transaction)
        .count()
}

#[test]
fn tipo_define_a_permissao() {
    assert_eq!(
        TipoImportacao::parse("MEMBROS").map(|t| t.as_str()),
        Some("MEMBROS")
    );
    assert_eq!(TipoImportacao::parse("outro"), None);
    for (perfil, tipo) in [
        ("Tesouraria", "MEMBROS"),
        ("Secretaria", "SALDOS"),
        ("Membro", "MEMBROS"),
    ] {
        let f = preparar(perfil);
        let res = enviar(&f, perfil, &corpo(tipo, json!([membro(2, "")])));
        assert_eq!(
            erro(&res),
            (403, "ERR_ACESSO_NEGADO".into()),
            "{perfil} {tipo}"
        );
        assert_eq!(transacoes(&f), 0);
    }
}

#[test]
fn envelope_do_lote_e_validado() {
    let res = enviar(&preparar("Admin"), "Admin", &corpo("OUTRO", json!([])));
    assert_eq!(res.body_json()["fields"][0]["code"], "ERR_TIPO_INVALIDO");

    let ruim = json!({ "import_id": "x", "lote_seq": 0, "tipo": "MEMBROS", "registros": [] });
    let res = enviar(&preparar("Admin"), "Admin", &ruim);
    assert_eq!(res.status, 422);
    assert_eq!(
        codigos(&res)
            .iter()
            .map(|c| c.0.as_str())
            .collect::<Vec<_>>(),
        ["ERR_ID_INVALIDO", "ERR_VALOR_INVALIDO", "ERR_LOTE_TAMANHO"]
    );
    let muitos: Vec<Value> = (0..51).map(|i| membro(i, "")).collect();
    let res = enviar(
        &preparar("Admin"),
        "Admin",
        &corpo("MEMBROS", json!(muitos)),
    );
    assert_eq!(codigos(&res)[0].0, "ERR_LOTE_TAMANHO");

    let res = enviar(&preparar("Admin"), "Admin", &corpo("MEMBROS", json!([1])));
    assert_eq!(erro(&res), (400, "ERR_JSON_INVALIDO".into()));
}

#[test]
fn membro_invalido_recusa_o_lote_com_linha_e_codigo() {
    let registros = json!([
        membro(2, ""),
        { "linha": 3, "nome_completo": "X", "cpf": "123", "consentimento_em": "2020-01-01" },
        { "linha": 4, "nome_completo": "Pessoa Sem Termo" },
        { "linha": 5, "nome_completo": "Pessoa do Futuro", "consentimento_em": "2030-01-01" },
    ]);
    let f = preparar("Secretaria");
    let res = enviar(&f, "Secretaria", &corpo("MEMBROS", registros));
    assert_eq!(erro(&res), (422, "ERR_LOTE_INVALIDO".into()));
    assert_eq!(res.body_json()["params"]["linha"], 3);
    let codigos = codigos(&res);
    for esperado in [
        ("ERR_NOME_INVALIDO", 3),
        ("ERR_CPF_INVALIDO", 3),
        ("ERR_CONSENTIMENTO_OBRIGATORIO", 4),
        ("ERR_CONSENTIMENTO_OBRIGATORIO", 5),
    ] {
        assert!(
            codigos.contains(&(esperado.0.into(), esperado.1)),
            "{esperado:?}"
        );
    }
    assert_eq!(transacoes(&f), 0);

    let repetidos = json!([
        membro(2, "00000001830"),
        membro(3, ""),
        membro(4, "000.000.018-30")
    ]);
    let res = enviar(&preparar("Admin"), "Admin", &corpo("MEMBROS", repetidos));
    assert_eq!(erro(&res), (422, "ERR_CPF_REPETIDO_NO_LOTE".into()));
    assert_eq!(res.body_json()["params"]["linha"], 4);
}

#[test]
fn lote_de_membros_grava_numa_transacao_e_ignora_perfil() {
    let f = preparar("Secretaria");
    let registros = json!([
        membro(2, "00000001830"),
        { "linha": 3, "nome_completo": "  J   Exemplo ", "consentimento_em": "2020-01-01" },
        { "linha": 4, "nome_completo": "Outra Pessoa", "nome_exibicao": "Outra", "consentimento_em": "2020-01-01" },
    ]);
    f.db.push_rows(Vec::new());
    gravado(&f, 3, 2, 1);
    let res = enviar(&f, "Secretaria", &corpo("MEMBROS", registros));
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    assert_eq!(
        res.body_json(),
        json!({ "lote_seq": 1, "inseridos": 2, "ignorados": 1 })
    );

    let calls = f.db.calls.borrow();
    let tx = calls
        .iter()
        .find(|c| c.kind == CallKind::Transaction)
        .expect("transação");
    assert_eq!(tx.stmts.len(), 5);
    let primeiro = &tx.stmts[0].args;
    assert!(primeiro.contains(&DbValue::from("Membro")));
    assert!(!primeiro.contains(&DbValue::from("Admin")));
    assert!(primeiro.contains(&DbValue::from("2020-05-10T12:00:00Z")));
    assert!(primeiro.contains(&DbValue::from("Pessoa")));
    assert!(tx.stmts[1].args.contains(&DbValue::from("J Exemplo")));
    assert!(tx.stmts[3].sql.starts_with("INSERT INTO importacao_lotes"));
}

#[test]
fn reenvio_devolve_o_resultado_ou_recusa_conteudo_diferente() {
    let registros = json!([membro(2, "")]);
    let f = preparar("Admin");
    f.db.push_rows(vec![lote_row(&hash("MEMBROS", &registros), 1, 0)]);
    let res = enviar(&f, "Admin", &corpo("MEMBROS", registros.clone()));
    assert_eq!(
        (res.status, res.body_json()["inseridos"].as_i64()),
        (200, Some(1))
    );
    assert_eq!(transacoes(&f), 0);

    let f = preparar("Admin");
    f.db.push_rows(vec![lote_row("outro", 1, 0)]);
    let res = enviar(&f, "Admin", &corpo("MEMBROS", registros));
    assert_eq!(erro(&res), (422, "ERR_LOTE_DIVERGENTE".into()));
}

#[test]
fn falhas_da_transacao_de_membros() {
    let registros = json!([membro(2, "")]);
    // Envio simultâneo: a chave do lote já existe quando a transação tenta gravar.
    let f = preparar("Admin");
    f.db.push_rows(Vec::new());
    f.db.push_err(DbError::Unique("importacao_lotes".into()));
    f.db.push_rows(vec![lote_row(&hash("MEMBROS", &registros), 1, 0)]);
    let res = enviar(&f, "Admin", &corpo("MEMBROS", registros.clone()));
    assert_eq!(res.status, 200, "{:?}", res.body_json());

    let f = preparar("Admin");
    f.db.push_rows(Vec::new());
    f.db.push_err(DbError::Unique("membros".into()));
    let res = enviar(&f, "Admin", &corpo("MEMBROS", registros.clone()));
    assert_eq!(erro(&res), (409, "ERR_CONFLITO".into()));

    let f = preparar("Admin");
    f.db.push_rows(Vec::new());
    f.db.push_err(DbError::Unavailable);
    let res = enviar(&f, "Admin", &corpo("MEMBROS", registros.clone()));
    assert_eq!(res.status, 503);

    // Transação sem o registro do lote é erro interno.
    let f = preparar("Admin");
    let res = enviar(&f, "Admin", &corpo("MEMBROS", registros));
    assert_eq!(res.status, 500);
}

/// Fila dos saldos: lote inexistente, fundos e meses fechados.
fn com_fundos(perfil: &str, fechada: Option<&str>) -> Fakes {
    let f = preparar(perfil);
    f.db.push_rows(Vec::new());
    f.db.push_rows(vec![fundo_row()]);
    let fechados = fechada
        .map(|competencia| {
            row(&[
                ("competencia", competencia.into()),
                ("total_entradas_centavos", DbValue::Integer(0)),
                ("total_saidas_centavos", DbValue::Integer(0)),
                ("repasse_missoes_total_centavos", DbValue::Integer(0)),
                ("complemento_caixa_missoes_centavos", DbValue::Integer(0)),
                ("fechado_por_nome", "Exemplo".into()),
                ("fechado_em", "2026-11-01T00:00:00Z".into()),
            ])
        })
        .into_iter()
        .collect();
    f.db.push_rows(fechados);
    f
}

#[test]
fn saldo_invalido_repetido_ou_em_mes_fechado() {
    let registros = json!([
        saldo(2, "XYZ", "", 0),
        { "linha": 3, "fundo": "GERAL", "competencia": "2030-01", "valor_centavos": "10", "descricao": "ab" },
    ]);
    let res = enviar(
        &com_fundos("Tesouraria", None),
        "Tesouraria",
        &corpo("SALDOS", registros),
    );
    assert_eq!(erro(&res), (422, "ERR_LOTE_INVALIDO".into()));
    let codigos = codigos(&res);
    for esperado in [
        ("ERR_FUNDO_INVALIDO", 2),
        ("ERR_COMPETENCIA_INVALIDA", 2),
        ("ERR_VALOR_INVALIDO", 2),
        ("ERR_COMPETENCIA_FUTURA", 3),
        ("ERR_VALOR_INVALIDO", 3),
        ("ERR_DESCRICAO_INVALIDA", 3),
    ] {
        assert!(
            codigos.contains(&(esperado.0.into(), esperado.1)),
            "{esperado:?}"
        );
    }

    let repetidos = json!([
        saldo(2, "GERAL", "2026-10", 100),
        saldo(3, "geral", "2026-10", 200)
    ]);
    let res = enviar(
        &com_fundos("Tesouraria", None),
        "Tesouraria",
        &corpo("SALDOS", repetidos),
    );
    assert_eq!(erro(&res), (409, "ERR_SALDO_JA_INFORMADO".into()));
    assert_eq!(res.body_json()["params"]["linha"], 3);

    let f = com_fundos("Tesouraria", Some("2026-10"));
    let registros = json!([saldo(2, "GERAL", "2026-10", 100)]);
    let res = enviar(&f, "Tesouraria", &corpo("SALDOS", registros));
    assert_eq!(erro(&res), (409, "ERR_COMPETENCIA_FECHADA".into()));
    assert_eq!(res.body_json()["params"]["linha"], 2);
    assert_eq!(transacoes(&f), 0);
}

#[test]
fn saldo_grava_lancamento_inicial_e_recusa_duplicado() {
    let registros = json!([
        saldo(2, "GERAL", "2026-10", 150_000),
        { "linha": 3, "fundo": "GERAL", "competencia": "2026-11", "valor_centavos": 1, "descricao": "Saldo do livro caixa" },
    ]);
    let f = com_fundos("Tesouraria", None);
    gravado(&f, 2, 2, 0);
    let res = enviar(&f, "Tesouraria", &corpo("SALDOS", registros.clone()));
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    let sql = f.db.sql().join("\n");
    assert!(sql.contains("CASE WHEN n.q = ?"));
    let calls = f.db.calls.borrow();
    let tx = calls
        .iter()
        .find(|c| c.kind == CallKind::Transaction)
        .expect("transação");
    assert!(tx.stmts[0].args.contains(&DbValue::from("SALDO_INICIAL")));
    assert!(
        tx.stmts[0]
            .args
            .contains(&DbValue::from("Saldo inicial - Fundo Geral"))
    );
    assert!(
        tx.stmts[1]
            .args
            .contains(&DbValue::from("Saldo do livro caixa"))
    );
    drop(calls);

    let f = com_fundos("Tesouraria", None);
    f.db.push_err(DbError::Check("importacao_lotes".into()));
    f.db.push(vec![
        rows(Vec::new()),
        rows(vec![row(&[("1", DbValue::Integer(1))])]),
    ]);
    let res = enviar(&f, "Tesouraria", &corpo("SALDOS", registros.clone()));
    assert_eq!(erro(&res), (409, "ERR_SALDO_JA_INFORMADO".into()));
    assert_eq!(res.body_json()["params"]["linha"], 3);

    // `CHECK` sem saldo existente: não é duplicidade.
    let f = com_fundos("Tesouraria", None);
    f.db.push_err(DbError::Check("outra".into()));
    let res = enviar(&f, "Tesouraria", &corpo("SALDOS", registros.clone()));
    assert_eq!(erro(&res), (422, "ERR_RESTRICAO".into()));

    let f = com_fundos("Tesouraria", None);
    f.db.push_err(DbError::Unique("importacao_lotes".into()));
    f.db.push_rows(vec![lote_row(&hash("SALDOS", &registros), 2, 0)]);
    let res = enviar(&f, "Tesouraria", &corpo("SALDOS", registros.clone()));
    assert_eq!(res.status, 200, "{:?}", res.body_json());

    let f = com_fundos("Tesouraria", None);
    f.db.push_err(DbError::Trigger("ERR_COMPETENCIA_FECHADA".into()));
    let res = enviar(&f, "Tesouraria", &corpo("SALDOS", registros));
    assert_eq!(erro(&res), (409, "ERR_COMPETENCIA_FECHADA".into()));
}

//! Codec Hrana e `HranaDb` com transporte roteirizado.

use futures_executor::block_on;
use genova_core::application::ports::{DbError, DbPort, DbValue, Stmt, TransportError};
use genova_core::infrastructure::hrana::{HranaDb, erro_sql};
use genova_core::testing::FakeTransport;
use serde_json::{Value, json};

fn db(
    respostas: Vec<Result<(u16, String), TransportError>>,
) -> (HranaDb<FakeTransport>, FakeTransport) {
    let transport = FakeTransport::default();
    transport.respostas.borrow_mut().extend(respostas);
    (
        HranaDb::new(transport.clone(), "libsql://banco.example.com/", "tok"),
        transport,
    )
}

fn ok(results: Value) -> Result<(u16, String), TransportError> {
    Ok((
        200,
        json!({ "baton": null, "results": results }).to_string(),
    ))
}

fn execute_ok(result: Value) -> Value {
    json!({ "type": "ok", "response": { "type": "execute", "result": result } })
}

fn result(rows: Value) -> Value {
    json!({ "cols": [{ "name": "a" }, { "name": "b" }, { "name": "c" }], "rows": rows, "affected_row_count": 2 })
}

#[test]
fn query_codifica_argumentos_e_decodifica_linhas() {
    let rows = json!([[{ "type": "integer", "value": "9" }, { "type": "text", "value": "x" }, { "type": "null" }]]);
    let (db, transport) = db(vec![ok(json!([execute_ok(result(rows))]))]);
    let stmt = Stmt::new("SELECT ?, ?, ?")
        .bind(9_i64)
        .bind("x")
        .bind(DbValue::Null);
    let saida = block_on(db.query(stmt)).expect("query");
    assert_eq!(saida.rows_affected, 2);
    assert_eq!(saida.rows[0].int("a").expect("a"), 9);
    assert_eq!(saida.rows[0].text("b").expect("b"), "x");
    assert_eq!(saida.rows[0].opt_text("c").expect("c"), None);

    let (url, bearer, body) = transport.enviados.borrow()[0].clone();
    assert_eq!(url, "https://banco.example.com/v2/pipeline");
    assert_eq!(bearer, "tok");
    let body: Value = serde_json::from_str(&body).expect("json");
    let args = &body["requests"][0]["stmt"]["args"];
    assert_eq!(args[0], json!({ "type": "integer", "value": "9" }));
    assert_eq!(args[2], json!({ "type": "null" }));
    assert_eq!(body["requests"][1]["type"], "close");
}

#[test]
fn falhas_de_transporte_viram_indisponivel() {
    let casos = vec![
        Err(TransportError),
        Ok((500, String::new())),
        Ok((200, "nao e json".to_string())),
        Ok((200, "{}".to_string())),
        ok(json!([])),
    ];
    for resposta in casos {
        let (db, _) = db(vec![resposta]);
        assert_eq!(
            block_on(db.query(Stmt::new("SELECT 1"))),
            Err(DbError::Unavailable)
        );
    }
}

#[test]
fn respostas_malformadas_viram_protocolo() {
    let malformados = [
        json!({}),
        json!({ "cols": [] }),
        result(json!([1])),
        result(json!([[{ "type": "float", "value": 1.5 }]])),
        result(json!([[{ "type": "integer", "value": "x" }]])),
        result(json!([[{ "type": "text" }]])),
    ];
    for r in malformados {
        let (db, _) = db(vec![ok(json!([execute_ok(r)]))]);
        let erro = block_on(db.query(Stmt::new("SELECT 1"))).expect_err("protocolo");
        assert!(matches!(erro, DbError::Protocol(_)), "{erro:?}");
    }
}

#[test]
fn erro_de_statement() {
    let erro = json!({ "type": "error", "error": { "message": "SQLite error: UNIQUE constraint failed: membros.cpf" } });
    let (db, _) = db(vec![ok(json!([erro]))]);
    let saida = block_on(db.query(Stmt::new("INSERT")));
    assert_eq!(saida, Err(DbError::Unique("membros.cpf".to_string())));
}

#[test]
fn classificacao_das_mensagens() {
    let casos = [
        ("FOREIGN KEY constraint failed", DbError::ForeignKey),
        (
            "CHECK constraint failed: ativo IN (0, 1)",
            DbError::Check("restricao".into()),
        ),
        (
            "NOT NULL constraint failed: a.b",
            DbError::Check("restricao".into()),
        ),
        (
            "cannot store TEXT value in INT column a.b",
            DbError::Check("restricao".into()),
        ),
        (
            "SQLite error: ERR_COMPETENCIA_FECHADA",
            DbError::Trigger("ERR_COMPETENCIA_FECHADA".into()),
        ),
        (
            "ERR_LANCAMENTO_IMUTAVEL (19)",
            DbError::Trigger("ERR_LANCAMENTO_IMUTAVEL".into()),
        ),
        ("no such table: x", DbError::Protocol("erro sql".into())),
    ];
    for (mensagem, esperado) in casos {
        assert_eq!(erro_sql(mensagem), esperado, "{mensagem}");
    }
}

#[test]
fn batch_devolve_um_resultado_por_statement() {
    let rows = json!([]);
    let (db, _) = db(vec![ok(json!([
        execute_ok(result(rows.clone())),
        execute_ok(result(rows))
    ]))]);
    let saida = block_on(db.batch(vec![Stmt::new("A"), Stmt::new("B")])).expect("batch");
    assert_eq!(saida.len(), 2);
}

fn batch_ok(step_results: Value, step_errors: Value) -> Result<(u16, String), TransportError> {
    ok(
        json!([{ "type": "ok", "response": { "type": "batch", "result": {
        "step_results": step_results, "step_errors": step_errors
    } } }]),
    )
}

#[test]
fn transacao_condiciona_passos_e_faz_rollback() {
    let vazio = result(json!([]));
    let resposta = batch_ok(
        json!([vazio, vazio, vazio, vazio, null]),
        json!([null, null, null, null, null]),
    );
    let (db, transport) = db(vec![resposta]);
    let saida = block_on(db.transaction(vec![Stmt::new("A"), Stmt::new("B")])).expect("transacao");
    assert_eq!(saida.len(), 2);

    let body: Value = serde_json::from_str(&transport.enviados.borrow()[0].2).expect("json");
    let steps = &body["requests"][0]["batch"]["steps"];
    assert_eq!(steps[0]["stmt"]["sql"], "BEGIN IMMEDIATE");
    assert_eq!(steps[1]["condition"], json!({ "type": "ok", "step": 0 }));
    assert_eq!(steps[2]["condition"], json!({ "type": "ok", "step": 1 }));
    assert_eq!(steps[3]["stmt"]["sql"], "COMMIT");
    assert_eq!(
        steps[4]["condition"],
        json!({ "type": "not", "cond": { "type": "ok", "step": 3 } })
    );
    assert_eq!(steps[4]["stmt"]["sql"], "ROLLBACK");
}

#[test]
fn transacao_propaga_o_primeiro_erro() {
    let falha = json!({ "message": "FOREIGN KEY constraint failed" });
    let resposta = batch_ok(
        json!([{}, null, null, {}]),
        json!([null, falha, null, null]),
    );
    let (db1, _) = db(vec![resposta]);
    assert_eq!(
        block_on(db1.transaction(vec![Stmt::new("A")])),
        Err(DbError::ForeignKey)
    );

    let (db2, _) = db(vec![batch_ok(
        json!([{}, {}, null, null]),
        json!([null, null, null, null]),
    )]);
    let erro = block_on(db2.transaction(vec![Stmt::new("A")])).expect_err("sem commit");
    assert!(matches!(erro, DbError::Protocol(_)));

    let (db3, _) = db(vec![Err(TransportError)]);
    assert_eq!(block_on(db3.transaction(vec![])), Err(DbError::Unavailable));
}

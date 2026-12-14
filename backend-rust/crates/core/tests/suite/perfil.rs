//! Perfil próprio e família (spec `perfil-membro`).

use futures_executor::block_on;
use genova_core::application::ports::{DbError, DbValue, Row};
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{AGORA, CallKind, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const OUTRO: &str = "01930000-0000-7000-8000-000000000099";
const FAMILIA: &str = "01930000-0000-7000-8000-000000000301";

fn usuario(perfil: &str) -> Row {
    row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", DbValue::Null),
    ])
}

fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![usuario(perfil)]);
    f
}

fn enviar(f: &Fakes, perfil: &str, req: HttpRequest) -> HttpResponse {
    let req = req
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil);
    block_on(App::new(f.state.clone()).handle(req))
}

fn put(path: &str, corpo: &Value) -> HttpRequest {
    HttpRequest::new(Method::Put, path).json_body(corpo)
}

fn get(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Get, path)
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn cadastro() -> Row {
    let texto = |v: &str| DbValue::from(v);
    row(&[
        ("id", texto(EU)),
        ("nome_completo", texto("Pessoa Exemplo")),
        ("nome_exibicao", texto("Exemplo")),
        ("perfil", texto("Membro")),
        ("vinculo", texto("MEMBRO")),
        ("ativo", DbValue::Integer(1)),
        ("cpf", DbValue::Null),
        ("telefone", texto("11900000000")),
        ("email", texto("pessoa@example.com")),
        ("data_batismo", DbValue::Null),
        ("consentimento_lgpd_versao", texto("1.0")),
        ("consentimento_lgpd_em", texto(AGORA)),
        ("retencao_ate", DbValue::Null),
        ("anonimizado_em", DbValue::Null),
        ("created_at", texto(AGORA)),
        ("data_nascimento", texto("1985-01-12")),
        ("familia_id", texto(FAMILIA)),
        ("familia", texto("Família Exemplo")),
    ])
}

#[test]
fn meu_perfil_entrega_somente_os_proprios_dados() {
    let f = preparar("Membro");
    f.db.push(vec![
        rows(vec![cadastro()]),
        affected(1),
        rows(vec![]),
        rows(vec![]),
        rows(vec![]),
        rows(vec![row(&[("nome", "Pessoa Parente".into())])]),
    ]);
    let res = enviar(&f, "Membro", get("/api/perfil"));
    assert_eq!(res.status, 200);
    let body = res.body_json();
    assert_eq!(body["id"], EU);
    assert_eq!(body["data_nascimento"], "1985-01-12");
    assert_eq!(body["familia"], "Família Exemplo");
    assert_eq!(body["familiares"][0], "Pessoa Parente");
    assert_eq!(body["membro_desde"], AGORA);
    assert!(body.get("cpf").is_none());

    let f = preparar("Membro");
    assert_eq!(enviar(&f, "Membro", get("/api/perfil")).status, 404);
}

#[test]
fn edicao_propria_grava_os_tres_campos_e_audita() {
    let f = preparar("Membro");
    let corpo = json!({
        "nome_completo": "  Pessoa   Nova ",
        "telefone": "(11) 90000-0000",
        "data_nascimento": "1990-02-03"
    });
    assert_eq!(enviar(&f, "Membro", put("/api/perfil", &corpo)).status, 204);
    let calls = f.db.calls.borrow();
    let tx = &calls[1];
    assert_eq!(tx.kind, CallKind::Transaction);
    assert_eq!(tx.stmts[0].args[0], DbValue::from("Pessoa Nova"));
    assert_eq!(tx.stmts[0].args[1], DbValue::from("11900000000"));
    assert!(tx.stmts[1].sql.contains("membros_extra"));
    assert!(tx.stmts[2].sql.contains("auditoria_acoes"));
    assert_eq!(tx.stmts[2].args[3], DbValue::from("perfil.editar"));
}

#[test]
fn campo_proibido_responde_403_sem_gravar() {
    for campo in ["perfil", "vinculo", "email", "id", "ativo", "cpf"] {
        let f = preparar("Membro");
        let mut corpo = json!({ "nome_completo": "Pessoa Exemplo" });
        corpo[campo] = json!("Admin");
        let res = enviar(&f, "Membro", put("/api/perfil", &corpo));
        assert_eq!(res.status, 403, "{campo}");
        assert_eq!(codigo(&res), "ERR_ACESSO_NEGADO");
        assert_eq!(f.db.calls.borrow().len(), 1);
    }
}

#[test]
fn edicao_propria_invalida_ou_sem_banco() {
    let f = preparar("Membro");
    let corpo = json!({ "nome_completo": "a", "telefone": "1", "data_nascimento": "2999-01-01" });
    let res = enviar(&f, "Membro", put("/api/perfil", &corpo));
    assert_eq!(res.status, 422);
    assert_eq!(res.body_json()["fields"].as_array().map(Vec::len), Some(3));

    let f = preparar("Membro");
    let corpo = json!({ "nome_completo": "Pessoa Exemplo", "telefone": null });
    f.db.push_err(DbError::Unavailable);
    assert_eq!(enviar(&f, "Membro", put("/api/perfil", &corpo)).status, 503);

    let f = preparar("Membro");
    assert_eq!(
        enviar(&f, "Membro", put("/api/perfil", &json!([]))).status,
        400
    );
}

#[test]
fn familias_sao_listadas_para_quem_organiza() {
    let f = preparar("Secretaria");
    f.db.push_rows(vec![row(&[
        ("id", FAMILIA.into()),
        ("nome", "Família Exemplo".into()),
        ("total", DbValue::Integer(2)),
    ])]);
    let res = enviar(&f, "Secretaria", get("/api/familias"));
    assert_eq!(res.body_json()["items"][0]["total"], 2);

    // Linha fora do contrato não vira lista parcial.
    let f = preparar("Admin");
    f.db.push_rows(vec![row(&[("id", FAMILIA.into())])]);
    assert_eq!(enviar(&f, "Admin", get("/api/familias")).status, 500);
    let f = preparar("Membro");
    assert_eq!(enviar(&f, "Membro", get("/api/familias")).status, 403);
    let f = preparar("Admin");
    f.db.push_err(DbError::Unavailable);
    assert_eq!(enviar(&f, "Admin", get("/api/familias")).status, 503);
}

fn situacao(anonimizado: bool) -> Row {
    row(&[
        ("perfil", "Membro".into()),
        ("vinculo", "MEMBRO".into()),
        ("ativo", DbValue::Integer(1)),
        (
            "anonimizado_em",
            anonimizado.then(|| AGORA.to_string()).into(),
        ),
    ])
}

fn definir(id: &str, corpo: Value) -> HttpRequest {
    put(&format!("/api/membros/{id}/familia"), &corpo)
}

fn com_alvo(perfil: &str) -> Fakes {
    let f = preparar(perfil);
    f.db.push_rows(vec![situacao(false)]);
    f
}

#[test]
fn familia_nova_existente_ou_nenhuma_na_mesma_transacao() {
    let f = com_alvo("Secretaria");
    let res = enviar(
        &f,
        "Secretaria",
        definir(OUTRO, json!({ "nova": " Família  Um " })),
    );
    assert_eq!(res.status, 204);
    let sql = f.db.sql().join("\n");
    assert!(sql.contains("INSERT INTO familias"));
    assert!(sql.contains("DELETE FROM familias"));
    assert!(sql.contains("auditoria_acoes"));
    assert_eq!(
        f.db.calls.borrow()[2].stmts[0].args[2],
        DbValue::from("Família Um")
    );

    let f = com_alvo("Admin");
    f.db.push_rows(vec![row(&[("id", FAMILIA.into())])]);
    let res = enviar(
        &f,
        "Admin",
        definir(OUTRO, json!({ "familia_id": FAMILIA })),
    );
    assert_eq!(res.status, 204);
    assert_eq!(
        f.db.calls.borrow()[3].stmts[0].args[2],
        DbValue::from(FAMILIA)
    );

    for corpo in [json!({}), json!({ "familia_id": "" })] {
        let f = com_alvo("Admin");
        assert_eq!(enviar(&f, "Admin", definir(OUTRO, corpo)).status, 204);
        assert_eq!(f.db.calls.borrow()[2].stmts[0].args[2], DbValue::Null);
    }
}

#[test]
fn familia_recusas() {
    for (corpo, esperado) in [
        (json!({ "nova": "a" }), "ERR_FAMILIA_NOME_INVALIDO"),
        (json!({ "familia_id": "x" }), "ERR_FAMILIA_INVALIDA"),
        (json!({ "familia_id": FAMILIA }), "ERR_FAMILIA_INVALIDA"),
    ] {
        let f = com_alvo("Admin");
        let res = enviar(&f, "Admin", definir(OUTRO, corpo));
        assert_eq!(res.body_json()["fields"][0]["code"], esperado);
    }

    let f = com_alvo("Admin");
    f.db.push_err(DbError::Unique("familias".into()));
    let res = enviar(&f, "Admin", definir(OUTRO, json!({ "nova": "Família" })));
    assert_eq!(codigo(&res), "ERR_FAMILIA_DUPLICADA");

    let f = com_alvo("Admin");
    f.db.push_err(DbError::Unavailable);
    assert_eq!(enviar(&f, "Admin", definir(OUTRO, json!({}))).status, 503);

    let f = preparar("Admin");
    f.db.push_rows(vec![situacao(true)]);
    let res = enviar(&f, "Admin", definir(OUTRO, json!({})));
    assert_eq!(codigo(&res), "ERR_MEMBRO_ANONIMIZADO");

    let f = preparar("Admin");
    assert_eq!(enviar(&f, "Admin", definir(OUTRO, json!({}))).status, 404);
    let f = preparar("Admin");
    assert_eq!(enviar(&f, "Admin", definir("x", json!({}))).status, 404);
    let f = preparar("Membro");
    assert_eq!(enviar(&f, "Membro", definir(OUTRO, json!({}))).status, 403);
    let f = preparar("Admin");
    f.db.push_rows(vec![situacao(false)]);
    let res = enviar(
        &f,
        "Admin",
        put(&format!("/api/membros/{OUTRO}/familia"), &json!([1])),
    );
    assert!(res.status >= 400);
    assert_eq!(f.db.calls.borrow().len(), 1);
}

//! Usuários, histórico, relatórios e configurações (spec `administracao`).

use std::rc::Rc;

use futures_executor::block_on;
use genova_core::application::ports::{DbError, DbValue, Row};
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{FakeMailer, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const OUTRO: &str = "01930000-0000-7000-8000-000000000099";

fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", "pessoa@example.com".into()),
    ])]);
    f
}

fn enviar(f: &Fakes, perfil: &str, req: HttpRequest) -> HttpResponse {
    let req = req
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil);
    block_on(App::new(f.state.clone()).handle(req))
}

fn get(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Get, path)
}

fn com(method: Method, path: &str, corpo: &Value) -> HttpRequest {
    HttpRequest::new(method, path).json_body(corpo)
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn contagem(total: i64) -> Row {
    row(&[("total", total.into())])
}

fn existe() -> Row {
    row(&[("id", OUTRO.into())])
}

#[test]
fn lista_usuarios_com_filtro() {
    let f = preparar("Admin");
    f.db.push(vec![
        rows(vec![row(&[
            ("id", OUTRO.into()),
            ("nome", "Pessoa Exemplo".into()),
            ("email", DbValue::Null),
            ("perfil", "Secretaria".into()),
            ("bloqueado", 0.into()),
            ("sessoes", 2.into()),
            ("convite_pendente", 1.into()),
        ])]),
        rows(vec![contagem(1)]),
    ]);
    let req = get("/api/usuarios")
        .query_value("q", " ana ")
        .query_value("perfil", "Secretaria");
    let body = enviar(&f, "Admin", req).body_json();
    assert_eq!(body["total"], 1);
    assert_eq!(body["items"][0]["sessoes"], 2);
    assert_eq!(body["items"][0]["convite_pendente"], true);
    assert_eq!(body["items"][0]["bloqueado"], false);
    let calls = f.db.calls.borrow();
    assert_eq!(calls[1].stmts[0].args[3], DbValue::from("Secretaria"));
    assert_eq!(calls[1].stmts[0].args[5], DbValue::from("ana"));
    drop(calls);

    let f = preparar("Secretaria");
    assert_eq!(enviar(&f, "Secretaria", get("/api/usuarios")).status, 403);
}

#[test]
fn acoes_sobre_usuarios_sao_protegidas_e_auditadas() {
    let base = format!("/api/usuarios/{OUTRO}");
    let perfil = json!({ "perfil": "Tesouraria" });
    let casos = [
        (
            com(Method::Put, &format!("{base}/perfil"), &perfil),
            "usuario.permissao",
        ),
        (
            com(Method::Post, &format!("{base}/bloqueio"), &json!({})),
            "usuario.bloquear",
        ),
        (
            com(Method::Post, &format!("{base}/desbloqueio"), &json!({})),
            "usuario.desbloquear",
        ),
        (
            com(Method::Post, &format!("{base}/revogacao"), &json!({})),
            "usuario.revogar",
        ),
    ];
    for (req, acao) in casos {
        let f = preparar("Admin");
        f.db.push_rows(vec![existe()]);
        f.db.push(vec![affected(1)]);
        let res = enviar(&f, "Admin", req.clone());
        assert_eq!(res.status, 204, "{acao}: {:?}", res.body_json());
        let calls = f.db.calls.borrow();
        let registro = &calls.last().expect("registro").stmts[0];
        assert_eq!(registro.args[3], DbValue::from(acao));
        assert_eq!(registro.args[5], DbValue::from(OUTRO));
        drop(calls);

        let f = preparar("Admin");
        assert_eq!(enviar(&f, "Admin", req).status, 404, "{acao}");
    }

    // Último Admin: nada é gravado e nada é registrado.
    for path in ["perfil", "bloqueio"] {
        let f = preparar("Admin");
        f.db.push_rows(vec![existe()]);
        f.db.push(vec![affected(0)]);
        let method = if path == "perfil" {
            Method::Put
        } else {
            Method::Post
        };
        let res = enviar(&f, "Admin", com(method, &format!("{base}/{path}"), &perfil));
        assert_eq!(codigo(&res), "ERR_OPERACAO_PROTEGIDA", "{path}");
        assert_eq!(f.db.calls.borrow().len(), 3);
    }

    // Sobre si mesmo.
    let f = preparar("Admin");
    f.db.push_rows(vec![existe()]);
    let path = format!("/api/usuarios/{EU}/bloqueio");
    let res = enviar(&f, "Admin", com(Method::Post, &path, &json!({})));
    assert_eq!(codigo(&res), "ERR_OPERACAO_PROTEGIDA");

    let f = preparar("Admin");
    let corpo = json!({ "perfil": "Pastor" });
    let res = enviar(
        &f,
        "Admin",
        com(Method::Put, &format!("{base}/perfil"), &corpo),
    );
    assert_eq!(res.status, 422);

    let f = preparar("Admin");
    let res = enviar(
        &f,
        "Admin",
        com(Method::Post, "/api/usuarios/x/bloqueio", &json!({})),
    );
    assert_eq!(res.status, 404);
}

#[test]
fn historico_filtra_por_periodo_e_autor() {
    let linha = row(&[
        ("id", "r1".into()),
        ("usuario", "Pessoa Exemplo".into()),
        ("acao", "comunicado.publicar".into()),
        ("entidade", "comunicado".into()),
        ("em", "2026-12-14T11:00:00Z".into()),
    ]);
    let f = preparar("Admin");
    f.db.push(vec![rows(vec![linha]), rows(vec![contagem(1)])]);
    let body = enviar(&f, "Admin", get("/api/auditoria")).body_json();
    assert_eq!(body["items"][0]["acao"], "comunicado.publicar");
    assert_eq!(
        f.db.calls.borrow()[1].stmts[0].args[1],
        DbValue::from("2026-11-14T12:00:00Z")
    );

    let f = preparar("Admin");
    let req = get("/api/auditoria")
        .query_value("dias", "7")
        .query_value("usuario", OUTRO);
    assert_eq!(enviar(&f, "Admin", req).status, 200);
    assert_eq!(
        f.db.calls.borrow()[1].stmts[0].args[2],
        DbValue::from(OUTRO)
    );

    for (nome, valor) in [("dias", "31"), ("dias", "x"), ("usuario", "x")] {
        let f = preparar("Admin");
        let req = get("/api/auditoria").query_value(nome, valor);
        assert_eq!(enviar(&f, "Admin", req).status, 422, "{nome}={valor}");
    }

    let f = preparar("Admin");
    f.db.push_rows(vec![row(&[
        ("id", OUTRO.into()),
        ("nome", "Pessoa Exemplo".into()),
    ])]);
    let body = enviar(&f, "Admin", get("/api/auditoria/usuarios")).body_json();
    assert_eq!(body["items"][0]["nome"], "Pessoa Exemplo");
}

#[test]
fn relatorio_esconde_contribuicoes_de_quem_nao_ve_lancamentos() {
    let roteiro = |f: &Fakes| {
        f.db.push_rows(vec![
            row(&[("vinculo", "MEMBRO".into()), ("total", 8.into())]),
            row(&[("vinculo", "VISITANTE".into()), ("total", 2.into())]),
        ]);
        f.db.push_rows(vec![row(&[
            ("id", "e1".into()),
            ("titulo", "Culto".into()),
            ("descricao", DbValue::Null),
            ("inicio", "2026-12-17T19:30".into()),
            ("fim", "2026-12-17T21:00".into()),
            ("local", DbValue::Null),
            ("responsavel", DbValue::Null),
            ("estado", "PUBLICADO".into()),
            ("inscrito", 0.into()),
            ("total_inscritos", 4.into()),
        ])]);
        f.db.push_rows(vec![
            row(&[("fundo", "Geral".into()), ("total", 1000.into())]),
            row(&[("fundo", "Missões".into()), ("total", 500.into())]),
        ]);
    };
    let f = preparar("Tesouraria");
    roteiro(&f);
    let body = enviar(&f, "Tesouraria", get("/api/relatorios")).body_json();
    assert_eq!(body["mes"], "2026-12");
    assert_eq!(body["membros"]["total"], 10);
    assert_eq!(body["eventos"][0]["inscritos"], 4);
    assert_eq!(body["contribuicoes"]["total_centavos"], 1500);

    let f = preparar("Secretaria");
    roteiro(&f);
    let req = get("/api/relatorios").query_value("mes", "2026-11");
    let body = enviar(&f, "Secretaria", req).body_json();
    assert_eq!(body["mes"], "2026-11");
    assert_eq!(body["contribuicoes"], Value::Null);
    assert_eq!(f.db.calls.borrow().len(), 3);

    let f = preparar("Admin");
    let req = get("/api/relatorios").query_value("mes", "2026-13");
    assert_eq!(enviar(&f, "Admin", req).status, 422);
}

#[test]
fn configuracoes_da_igreja() {
    let f = preparar("Membro");
    let body = enviar(&f, "Membro", get("/api/configuracoes")).body_json();
    assert_eq!(body, json!({ "nome": "", "endereco": null }));

    let f = preparar("Membro");
    f.db.push_rows(vec![row(&[
        ("nome", "Igreja Exemplo".into()),
        ("endereco", "Rua Exemplo, 123".into()),
    ])]);
    let body = enviar(&f, "Membro", get("/api/configuracoes")).body_json();
    assert_eq!(body["endereco"], "Rua Exemplo, 123");

    let put = |corpo: &Value| com(Method::Put, "/api/configuracoes", corpo);
    let f = preparar("Admin");
    let res = enviar(
        &f,
        "Admin",
        put(&json!({ "nome": " Igreja ", "endereco": " " })),
    );
    assert_eq!(res.status, 204);
    let calls = f.db.calls.borrow();
    assert_eq!(calls[1].stmts[0].args[1], DbValue::from("Igreja"));
    assert_eq!(calls[1].stmts[0].args[2], DbValue::Null);
    assert_eq!(
        calls[2].stmts[0].args[3],
        DbValue::from("configuracao.editar")
    );
    drop(calls);

    let f = preparar("Admin");
    let res = enviar(&f, "Admin", put(&json!({ "endereco": "x".repeat(201) })));
    assert_eq!(res.body_json()["fields"].as_array().map(Vec::len), Some(2));

    let f = preparar("Secretaria");
    let res = enviar(&f, "Secretaria", put(&json!({ "nome": "Igreja" })));
    assert_eq!(res.status, 403);
}

#[test]
fn falha_no_historico_nao_desfaz_a_resposta() {
    let f = preparar("Admin");
    f.db.push(vec![affected(1)]);
    f.db.push_err(DbError::Unavailable);
    let corpo = json!({ "nome": "Igreja" });
    let res = enviar(&f, "Admin", com(Method::Put, "/api/configuracoes", &corpo));
    assert_eq!(res.status, 204);
    let logs = f.logger.0.borrow();
    assert!(logs.iter().any(|e| e.code == Some("ERR_AUDITORIA")));
}

#[test]
fn convite_registra_o_membro_convidado() {
    let mut f = preparar("Admin");
    f.state.mailer = Some(Rc::new(FakeMailer::default()));
    f.db.push_rows(vec![row(&[
        ("perfil", "Membro".into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", "pessoa@example.com".into()),
    ])]);
    let corpo = json!({ "membro_id": OUTRO });
    let res = enviar(&f, "Admin", com(Method::Post, "/api/auth/convites", &corpo));
    assert_eq!(res.status, 201);
    let calls = f.db.calls.borrow();
    let registro = &calls.last().expect("registro").stmts[0];
    assert_eq!(registro.args[3], DbValue::from("acesso.convidar"));
    assert_eq!(registro.args[5], DbValue::from(OUTRO));
}

/// Linha sem as colunas esperadas é erro interno, sem vazar detalhe.
#[test]
fn linha_inesperada_vira_erro_interno() {
    let ruim = || row(&[("outra", 1.into())]);
    for path in [
        "/api/auditoria/usuarios",
        "/api/relatorios",
        "/api/configuracoes",
        "/api/painel/membro",
        "/api/aniversariantes",
    ] {
        let f = preparar("Admin");
        f.db.push_rows(vec![ruim()]);
        assert_eq!(enviar(&f, "Admin", get(path)).status, 500, "{path}");
    }

    let f = preparar("Admin");
    f.db.push_rows(vec![]);
    f.db.push_rows(vec![]);
    f.db.push_rows(vec![ruim()]);
    assert_eq!(enviar(&f, "Admin", get("/api/relatorios")).status, 500);
}

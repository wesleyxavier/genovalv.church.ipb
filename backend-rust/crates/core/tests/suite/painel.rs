//! Painel e aniversariantes (spec `painel`). Agora nos testes: 14/12/2026 09:00 em São Paulo.

use futures_executor::block_on;
use genova_core::application::ports::{DbValue, Row};
use genova_core::domain::administracao::comemoracao;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{Fakes, fakes, row, rows};
use serde_json::json;

const EU: &str = "01930000-0000-7000-8000-000000000002";

fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", DbValue::Null),
    ])]);
    f
}

fn get(f: &Fakes, perfil: &str, req: HttpRequest) -> HttpResponse {
    let req = req
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil);
    block_on(App::new(f.state.clone()).handle(req))
}

fn pedir(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Get, path)
}

fn comunicado(publica_em: &str) -> Row {
    row(&[
        ("id", "c1".into()),
        ("titulo", "Culto de Natal".into()),
        ("conteudo", "Venha".into()),
        ("imagem_key", DbValue::Null),
        ("estado", "PUBLICADO".into()),
        ("publica_em", publica_em.into()),
        ("expira_em", DbValue::Null),
    ])
}

fn contadores(avisos_na_semana: i64) -> Row {
    row(&[
        ("membros", 30.into()),
        ("eventos", 2.into()),
        ("avisos", 3.into()),
        ("comunicados_rascunho", 1.into()),
        ("eventos_rascunho", 0.into()),
        ("convites_sem_uso", 2.into()),
        ("avisos_na_semana", avisos_na_semana.into()),
    ])
}

#[test]
fn painel_do_membro_junta_eventos_inscricoes_e_avisos() {
    let f = preparar("Membro");
    f.db.push(vec![
        rows(vec![row(&[
            ("id", "e1".into()),
            ("titulo", "Culto de Oração".into()),
            ("inicio", "2026-12-17T19:30".into()),
            ("local", DbValue::Null),
            ("inscrito", 1.into()),
        ])]),
        rows(vec![row(&[("total", 2.into())])]),
    ]);
    f.db.push(vec![
        rows(vec![comunicado("2026-12-10"), comunicado("2026-12-01")]),
        rows(vec![row(&[("total", 2.into())])]),
    ]);
    let res = get(&f, "Membro", pedir("/api/painel/membro"));
    let body = res.body_json();
    assert_eq!(res.status, 200);
    assert_eq!(body["inscricoes"], 2);
    assert_eq!(body["eventos"][0]["inscrito"], true);
    assert_eq!(body["comunicados"][0]["novo"], true);
    assert_eq!(body["comunicados"][1]["novo"], false);
    let calls = f.db.calls.borrow();
    // Só o publicado e vigente, mesmo para quem gerencia.
    assert_eq!(calls[2].stmts[0].args[1], DbValue::Integer(0));
    drop(calls);

    let f = preparar("Admin");
    let res = get(&f, "Admin", pedir("/api/painel/membro"));
    assert_eq!(res.body_json()["inscricoes"], 0);
}

#[test]
fn painel_administrativo_traz_contadores_e_tarefas() {
    let f = preparar("Secretaria");
    f.db.push_rows(vec![contadores(0)]);
    let res = get(&f, "Secretaria", pedir("/api/painel/administrativo"));
    let body = res.body_json();
    assert_eq!(body["membros"], 30);
    assert_eq!(body["avisos"], 3);
    assert_eq!(
        body["tarefas"],
        json!([
            { "tipo": "COMUNICADOS_RASCUNHO", "total": 1 },
            { "tipo": "CONVITES_SEM_USO", "total": 2 },
            { "tipo": "AVISO_DA_SEMANA", "total": 1 },
        ])
    );

    let f = preparar("Admin");
    f.db.push_rows(vec![contadores(4)]);
    let res = get(&f, "Admin", pedir("/api/painel/administrativo"));
    assert_eq!(res.body_json()["tarefas"].as_array().map(Vec::len), Some(2));

    let f = preparar("Admin");
    let res = get(&f, "Admin", pedir("/api/painel/administrativo"));
    assert_eq!(res.body_json()["membros"], 0);

    let f = preparar("Membro");
    let res = get(&f, "Membro", pedir("/api/painel/administrativo"));
    assert_eq!(res.status, 403);
}

#[test]
fn aniversariantes_do_mes_com_idade() {
    let linha = |nascimento: &str| {
        row(&[
            ("id", "m1".into()),
            ("nome", "Pessoa Exemplo".into()),
            ("data", nascimento.into()),
        ])
    };
    let f = preparar("Secretaria");
    f.db.push_rows(vec![linha("1985-12-18"), linha("ruim")]);
    let res = get(&f, "Secretaria", pedir("/api/aniversariantes"));
    let body = res.body_json();
    assert_eq!(body["mes"], 12);
    assert_eq!(body["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(body["items"][0]["data"], "2026-12-18");
    assert_eq!(body["items"][0]["idade"], 41);
    assert_eq!(f.db.calls.borrow()[1].stmts[0].args[1], DbValue::from("12"));

    let f = preparar("Admin");
    let res = get(
        &f,
        "Admin",
        pedir("/api/aniversariantes").query_value("mes", "2"),
    );
    assert_eq!(res.body_json()["mes"], 2);
    assert_eq!(f.db.calls.borrow()[1].stmts[0].args[1], DbValue::from("02"));

    for mes in ["0", "13", "x"] {
        let f = preparar("Admin");
        let res = get(
            &f,
            "Admin",
            pedir("/api/aniversariantes").query_value("mes", mes),
        );
        assert_eq!(res.status, 422, "{mes}");
    }

    assert_eq!(
        comemoracao("2000-02-29", 2027),
        Some(("2027-03-01".to_string(), 27))
    );
    assert_eq!(
        comemoracao("2000-02-29", 2028),
        Some(("2028-02-29".to_string(), 28))
    );
    assert_eq!(comemoracao("20", 2027), None);
    assert_eq!(comemoracao("2000", 2027), None);
}

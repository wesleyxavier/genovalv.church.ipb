//! Células: validação, visibilidade do líder, participantes e reunião semanal.

use futures_executor::block_on;
use genova_core::application::ports::{DbValue, QueryResult, Row};
use genova_core::domain::celulas::{CelulaEntrada, DadosCelula, DadosReuniao, ReuniaoEntrada};
use genova_core::domain::shared::parse_utc;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{AGORA, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const CELULA: &str = "01930000-0000-7000-8000-000000000601";
const REUNIAO: &str = "01930000-0000-7000-8000-000000000701";
const PESSOA: &str = "01930000-0000-7000-8000-000000000201";

fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", DbValue::Null),
    ])]);
    f
}

fn enviar(
    f: &Fakes,
    perfil: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> HttpResponse {
    let mut req = HttpRequest::new(method, path)
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil);
    if let Some(body) = body {
        req = req.json_body(&body);
    }
    block_on(App::new(f.state.clone()).handle(req))
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn linha_celula(ativa: i64) -> Row {
    row(&[
        ("id", CELULA.into()),
        ("nome", "Grupo Vida".into()),
        ("lider_id", EU.into()),
        ("lider_nome", "Exemplo 5".into()),
        ("anfitriao_nome", "Casa Exemplo".into()),
        ("dia_semana", DbValue::Integer(3)),
        ("horario", "20:00".into()),
        ("ativa", DbValue::Integer(ativa)),
        ("total_membros", DbValue::Integer(1)),
    ])
}

fn detalhe(ativa: i64) -> Vec<QueryResult> {
    vec![
        rows(vec![linha_celula(ativa)]),
        rows(vec![row(&[
            ("membro_id", PESSOA.into()),
            ("nome", "Pessoa Exemplo".into()),
        ])]),
    ]
}

fn corpo_celula() -> Value {
    json!({ "nome": "Grupo Vida", "lider_id": EU, "anfitriao_nome": "Casa Exemplo", "dia_semana": 3, "horario": "20:00" })
}

fn corpo_reuniao() -> Value {
    json!({ "data_reuniao": "2026-12-09", "presentes_qtd": 8, "visitantes_qtd": 1, "oferta_centavos": 500, "pedidos_oracao": "Saúde" })
}

#[test]
fn celula_e_reuniao_validam_campos() {
    let erro = DadosCelula::validar(&CelulaEntrada::default()).expect_err("422");
    assert_eq!(erro.fields.len(), 5);
    let entrada: CelulaEntrada = serde_json::from_value(corpo_celula()).expect("json");
    assert!(DadosCelula::validar(&entrada).expect("ok").ativa);
    let ruim = CelulaEntrada {
        dia_semana: Some(7),
        ..entrada
    };
    assert_eq!(
        DadosCelula::validar(&ruim).expect_err("422").fields[0].code,
        "ERR_DIA_SEMANA_INVALIDO"
    );

    let agora = parse_utc(AGORA).expect("data");
    let ruim = ReuniaoEntrada {
        data_reuniao: "ontem".into(),
        presentes_qtd: -1,
        visitantes_qtd: 10_001,
        oferta_centavos: -1,
        pedidos_oracao: Some("x".repeat(1001)),
    };
    assert_eq!(
        DadosReuniao::validar(&ruim, agora)
            .expect_err("422")
            .fields
            .len(),
        5
    );
    let futura = ReuniaoEntrada {
        data_reuniao: "2026-12-15".into(),
        ..ReuniaoEntrada::default()
    };
    assert_eq!(
        DadosReuniao::validar(&futura, agora)
            .expect_err("422")
            .fields[0]
            .code,
        "ERR_DATA_REUNIAO_FUTURA"
    );
    let vazia = ReuniaoEntrada {
        data_reuniao: "2026-12-14".into(),
        pedidos_oracao: Some("  ".into()),
        ..ReuniaoEntrada::default()
    };
    assert_eq!(
        DadosReuniao::validar(&vazia, agora)
            .expect("ok")
            .pedidos_oracao,
        None
    );
}

#[test]
fn lider_ve_somente_as_suas_celulas() {
    let f = preparar("LiderCelula");
    f.db.push_rows(vec![linha_celula(1)]);
    let res = enviar(&f, "LiderCelula", Method::Get, "/api/celulas", None);
    assert_eq!(res.body_json()["items"][0]["nome"], "Grupo Vida");
    assert_eq!(f.db.calls.borrow()[1].stmts[0].args[1], DbValue::from(EU));

    let f = preparar("Admin");
    enviar(&f, "Admin", Method::Get, "/api/celulas", None);
    assert_eq!(f.db.calls.borrow()[1].stmts[0].args[1], DbValue::Null);

    let f = preparar("Membro");
    assert_eq!(
        enviar(&f, "Membro", Method::Get, "/api/celulas", None).status,
        403
    );

    let path = format!("/api/celulas/{CELULA}");
    let f = preparar("LiderCelula");
    f.db.push(detalhe(1));
    let res = enviar(&f, "LiderCelula", Method::Get, &path, None);
    assert_eq!(res.body_json()["membros"][0]["membro_id"], PESSOA);
    let f = preparar("LiderCelula");
    assert_eq!(
        enviar(&f, "LiderCelula", Method::Get, &path, None).status,
        404
    );
    let f = preparar("Admin");
    assert_eq!(
        enviar(&f, "Admin", Method::Get, "/api/celulas/x", None).status,
        404
    );
}

#[test]
fn somente_quem_gerencia_cria_edita_e_altera_participantes() {
    let path = format!("/api/celulas/{CELULA}");
    let membro = format!("{path}/membros/{PESSOA}");

    let f = preparar("Secretaria");
    f.db.push(vec![affected(1)]);
    let res = enviar(
        &f,
        "Secretaria",
        Method::Post,
        "/api/celulas",
        Some(corpo_celula()),
    );
    assert_eq!(res.status, 201);
    let f = preparar("Secretaria");
    let res = enviar(
        &f,
        "Secretaria",
        Method::Post,
        "/api/celulas",
        Some(corpo_celula()),
    );
    assert_eq!(res.body_json()["fields"][0]["code"], "ERR_LIDER_INVALIDO");
    let f = preparar("LiderCelula");
    let res = enviar(
        &f,
        "LiderCelula",
        Method::Post,
        "/api/celulas",
        Some(corpo_celula()),
    );
    assert_eq!(res.status, 403);

    let f = preparar("Admin");
    f.db.push(detalhe(1));
    f.db.push(vec![affected(1)]);
    assert_eq!(
        enviar(&f, "Admin", Method::Put, &path, Some(corpo_celula())).status,
        204
    );
    let f = preparar("Admin");
    f.db.push(detalhe(1));
    assert_eq!(
        enviar(&f, "Admin", Method::Put, &path, Some(corpo_celula())).status,
        422
    );
    let f = preparar("Admin");
    assert_eq!(
        enviar(&f, "Admin", Method::Put, &path, Some(corpo_celula())).status,
        404
    );

    let f = preparar("Admin");
    f.db.push(detalhe(1));
    f.db.push(vec![
        affected(1),
        rows(vec![row(&[("membro_id", PESSOA.into())])]),
    ]);
    assert_eq!(enviar(&f, "Admin", Method::Put, &membro, None).status, 204);
    let f = preparar("Admin");
    f.db.push(detalhe(1));
    let res = enviar(&f, "Admin", Method::Put, &membro, None);
    assert_eq!(codigo(&res), "ERR_PARTICIPANTE_INVALIDO");
    let f = preparar("Admin");
    f.db.push(detalhe(1));
    assert_eq!(
        enviar(&f, "Admin", Method::Delete, &membro, None).status,
        204
    );
    for method in [Method::Put, Method::Delete] {
        let f = preparar("Admin");
        assert_eq!(enviar(&f, "Admin", method, &membro, None).status, 404);
    }
}

#[test]
fn reunioes_historico_registro_e_correcao() {
    let path = format!("/api/celulas/{CELULA}/reunioes");
    let uma = format!("{path}/{REUNIAO}");
    let linha = row(&[
        ("id", REUNIAO.into()),
        ("data_reuniao", "2026-12-09".into()),
        ("presentes_qtd", DbValue::Integer(8)),
        ("visitantes_qtd", DbValue::Integer(1)),
        ("oferta_centavos", DbValue::Integer(500)),
        ("pedidos_oracao", DbValue::Null),
    ]);

    let f = preparar("LiderCelula");
    f.db.push(detalhe(1));
    f.db.push(vec![
        rows(vec![row(&[("total", DbValue::Integer(3))])]),
        rows(vec![linha]),
    ]);
    let corpo = enviar(&f, "LiderCelula", Method::Get, &path, None).body_json();
    assert_eq!(
        (
            corpo["total"].as_i64(),
            corpo["items"][0]["presentes_qtd"].as_i64()
        ),
        (Some(3), Some(8))
    );
    let f = preparar("Admin");
    f.db.push(detalhe(1));
    let corpo = enviar(&f, "Admin", Method::Get, &path, None).body_json();
    assert_eq!(corpo["total"], 0);

    let post = |f: &Fakes| enviar(f, "LiderCelula", Method::Post, &path, Some(corpo_reuniao()));
    let f = preparar("LiderCelula");
    f.db.push(detalhe(1));
    f.db.push(vec![affected(1)]);
    assert_eq!(post(&f).status, 201);
    assert!(
        f.db.sql()
            .iter()
            .all(|s| !s.contains("lancamentos_financeiros"))
    );
    let f = preparar("LiderCelula");
    f.db.push(detalhe(1));
    assert_eq!(codigo(&post(&f)), "ERR_REUNIAO_DUPLICADA");
    let f = preparar("LiderCelula");
    assert_eq!(post(&f).status, 404, "célula alheia");
    let f = preparar("LiderCelula");
    f.db.push(detalhe(0));
    assert_eq!(codigo(&post(&f)), "ERR_CELULA_INATIVA");

    let put = |resposta: Vec<QueryResult>| {
        let f = preparar("Admin");
        f.db.push(detalhe(1));
        f.db.push(resposta);
        enviar(&f, "Admin", Method::Put, &uma, Some(corpo_reuniao()))
    };
    assert_eq!(put(vec![affected(1)]).status, 204);
    let existe = rows(vec![row(&[("id", REUNIAO.into())])]);
    assert_eq!(
        codigo(&put(vec![affected(0), existe])),
        "ERR_REUNIAO_DUPLICADA"
    );
    assert_eq!(put(vec![affected(0)]).status, 404);
}

/// Coluna ausente na resposta do banco vira erro interno, nunca dado parcial.
#[test]
fn linha_inesperada_do_banco_e_erro_interno() {
    let ruim = || rows(vec![row(&[("x", DbValue::Null)])]);
    let f = preparar("Admin");
    f.db.push(vec![rows(vec![linha_celula(1)]), ruim()]);
    let path = format!("/api/celulas/{CELULA}");
    assert_eq!(enviar(&f, "Admin", Method::Get, &path, None).status, 500);

    let f = preparar("Admin");
    f.db.push(detalhe(1));
    f.db.push(vec![rows(vec![]), ruim()]);
    let path = format!("/api/celulas/{CELULA}/reunioes");
    assert_eq!(enviar(&f, "Admin", Method::Get, &path, None).status, 500);
}

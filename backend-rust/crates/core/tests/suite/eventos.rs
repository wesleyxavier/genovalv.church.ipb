//! Eventos e inscrições (spec `eventos`). Agora nos testes: 14/12/2026 09:00 em São Paulo.

use futures_executor::block_on;
use genova_core::application::ports::{DbValue, Row};
use genova_core::domain::eventos::limites_do_mes;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{CallKind, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const ID: &str = "01930000-0000-7000-8000-000000000601";

fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", DbValue::Null),
    ])]);
    f
}

fn enviar(f: &Fakes, perfil: &str, req: HttpRequest) -> HttpResponse {
    let req = req
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil);
    block_on(App::new(f.state.clone()).handle(req))
}

fn pedir(method: Method, path: &str) -> HttpRequest {
    HttpRequest::new(method, path)
}

fn com(method: Method, path: &str, corpo: &Value) -> HttpRequest {
    HttpRequest::new(method, path).json_body(corpo)
}

fn evento(estado: &str, fim: &str) -> Row {
    row(&[
        ("id", ID.into()),
        ("titulo", "Conferência de Jovens".into()),
        ("descricao", DbValue::Null),
        ("inicio", "2026-12-14T08:00".into()),
        ("fim", fim.into()),
        ("local", "Templo".into()),
        ("responsavel", DbValue::Null),
        ("estado", estado.into()),
        ("inscrito", 1.into()),
        ("total_inscritos", 3.into()),
    ])
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn campos(res: &HttpResponse) -> Vec<String> {
    res.body_json()["fields"]
        .as_array()
        .map(|fields| {
            fields
                .iter()
                .map(|f| f["code"].as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn valido() -> Value {
    json!({
        "titulo": "Culto de Oração",
        "inicio": "2026-12-17T19:30",
        "fim": "2026-12-17T21:00",
        "local": " Templo ",
        "descricao": ""
    })
}

#[test]
fn agenda_do_mes_atual_esconde_rascunho_e_total_do_membro() {
    let f = preparar("Membro");
    f.db.push_rows(vec![evento("PUBLICADO", "2026-12-14T09:00")]);
    let res = enviar(&f, "Membro", pedir(Method::Get, "/api/eventos"));
    let body = res.body_json();
    assert_eq!(res.status, 200);
    assert_eq!(body["mes"], "2026-12");
    assert_eq!(body["items"][0]["inscrito"], true);
    assert_eq!(body["items"][0]["encerrado"], false);
    assert!(body["items"][0].get("total_inscritos").is_none());
    let calls = f.db.calls.borrow();
    let args = &calls[1].stmts[0].args;
    assert_eq!(args[2], DbValue::Integer(0));
    assert_eq!(args[3], DbValue::from("2027-01-01T00:00"));
    assert_eq!(args[4], DbValue::from("2026-12-01T00:00"));
    drop(calls);

    let f = preparar("Secretaria");
    f.db.push_rows(vec![evento("RASCUNHO", "2026-12-14T08:59")]);
    let res = enviar(
        &f,
        "Secretaria",
        pedir(Method::Get, "/api/eventos").query_value("mes", "2026-11"),
    );
    let body = res.body_json();
    assert_eq!(body["mes"], "2026-11");
    assert_eq!(body["items"][0]["encerrado"], true);
    assert_eq!(body["items"][0]["total_inscritos"], 3);

    for mes in ["2026", "2026-13", "2026-1-"] {
        let f = preparar("Membro");
        let res = enviar(
            &f,
            "Membro",
            pedir(Method::Get, "/api/eventos").query_value("mes", mes),
        );
        assert_eq!(campos(&res), ["ERR_VALOR_INVALIDO"], "{mes}");
    }
    assert_eq!(
        limites_do_mes("2026-02").map(|(_, ate)| ate),
        Some("2026-03-01T00:00".to_string())
    );
}

#[test]
fn detalhe_e_404_para_o_que_nao_existe() {
    let path = format!("/api/eventos/{ID}");
    let f = preparar("Membro");
    f.db.push_rows(vec![evento("CANCELADO", "2026-12-20T10:00")]);
    let res = enviar(&f, "Membro", pedir(Method::Get, &path));
    assert_eq!(res.body_json()["estado"], "CANCELADO");

    let f = preparar("Membro");
    assert_eq!(enviar(&f, "Membro", pedir(Method::Get, &path)).status, 404);
    let f = preparar("Membro");
    let res = enviar(&f, "Membro", pedir(Method::Get, "/api/eventos/x"));
    assert_eq!(res.status, 404);
}

#[test]
fn criacao_valida_datas_e_audita() {
    let f = preparar("Secretaria");
    let res = enviar(
        &f,
        "Secretaria",
        com(Method::Post, "/api/eventos", &valido()),
    );
    assert_eq!(res.status, 201);
    let calls = f.db.calls.borrow();
    assert_eq!(calls[1].kind, CallKind::Transaction);
    assert_eq!(calls[1].stmts[0].args[3], DbValue::Null);
    assert_eq!(calls[1].stmts[0].args[6], DbValue::from("Templo"));
    assert_eq!(calls[1].stmts[0].args[8], DbValue::from("RASCUNHO"));
    assert_eq!(calls[1].stmts[1].args[3], DbValue::from("evento.criar"));
    drop(calls);

    let f = preparar("Admin");
    let mut corpo = valido();
    corpo["publicar"] = json!(true);
    enviar(&f, "Admin", com(Method::Post, "/api/eventos", &corpo));
    assert_eq!(
        f.db.calls.borrow()[1].stmts[0].args[8],
        DbValue::from("PUBLICADO")
    );

    let f = preparar("Admin");
    let corpo = json!({
        "inicio": "2026-12-17", "fim": "17/12T10:00",
        "local": "x".repeat(121), "responsavel": "x".repeat(121), "descricao": "x".repeat(2001)
    });
    let res = enviar(&f, "Admin", com(Method::Post, "/api/eventos", &corpo));
    assert_eq!(
        campos(&res),
        [
            "ERR_TITULO_INVALIDO",
            "ERR_TEXTO_LONGO",
            "ERR_TEXTO_LONGO",
            "ERR_TEXTO_LONGO",
            "ERR_DATA_HORA_INVALIDA",
            "ERR_DATA_HORA_INVALIDA"
        ]
    );

    let f = preparar("Admin");
    let mut corpo = valido();
    corpo["fim"] = json!("2026-12-17T19:29");
    let res = enviar(&f, "Admin", com(Method::Post, "/api/eventos", &corpo));
    assert_eq!(campos(&res), ["ERR_FIM_ANTES_DO_INICIO"]);

    let f = preparar("Membro");
    let res = enviar(&f, "Membro", com(Method::Post, "/api/eventos", &valido()));
    assert_eq!(res.status, 403);
}

#[test]
fn edicao_publicacao_e_cancelamento_respeitam_o_estado() {
    let base = format!("/api/eventos/{ID}");
    let publicacao = format!("{base}/publicacao");
    let cancelamento = format!("{base}/cancelamento");
    for (req, acao) in [
        (com(Method::Put, &base, &valido()), "evento.editar"),
        (
            com(Method::Post, &publicacao, &json!({})),
            "evento.publicar",
        ),
        (
            com(Method::Post, &cancelamento, &json!({})),
            "evento.cancelar",
        ),
    ] {
        let f = preparar("Admin");
        f.db.push_rows(vec![evento("PUBLICADO", "2026-12-20T10:00")]);
        f.db.push(vec![affected(1), affected(1)]);
        let res = enviar(&f, "Admin", req.clone());
        assert_eq!(res.status, 204, "{acao}");
        assert_eq!(f.db.calls.borrow()[2].stmts[1].args[3], DbValue::from(acao));

        let f = preparar("Admin");
        f.db.push_rows(vec![evento("CANCELADO", "2026-12-20T10:00")]);
        let res = enviar(&f, "Admin", req.clone());
        assert_eq!(codigo(&res), "ERR_EVENTO_ESTADO", "{acao}");

        let f = preparar("Admin");
        assert_eq!(enviar(&f, "Admin", req).status, 404);
    }
}

#[test]
fn inscricao_somente_em_publicado_e_nao_encerrado() {
    let path = format!("/api/eventos/{ID}/inscricao");
    for (method, comando) in [
        (Method::Put, "INSERT OR IGNORE INTO inscricoes"),
        (Method::Delete, "DELETE FROM inscricoes"),
    ] {
        let f = preparar("Membro");
        f.db.push_rows(vec![evento("PUBLICADO", "2026-12-14T09:00")]);
        let res = enviar(&f, "Membro", pedir(method, &path));
        assert_eq!(res.status, 204);
        assert!(f.db.sql().iter().any(|sql| sql.starts_with(comando)));

        for (estado, fim, erro) in [
            ("PUBLICADO", "2026-12-14T08:59", "ERR_EVENTO_ENCERRADO"),
            ("CANCELADO", "2026-12-20T10:00", "ERR_EVENTO_CANCELADO"),
            ("RASCUNHO", "2026-12-20T10:00", "ERR_EVENTO_NAO_PUBLICADO"),
        ] {
            let f = preparar("Membro");
            f.db.push_rows(vec![evento(estado, fim)]);
            let res = enviar(&f, "Membro", pedir(method, &path));
            assert_eq!(res.status, 422);
            assert_eq!(codigo(&res), erro);
        }

        let f = preparar("Membro");
        assert_eq!(enviar(&f, "Membro", pedir(method, &path)).status, 404);
    }
}

#[test]
fn minhas_inscricoes_sao_paginadas() {
    let f = preparar("Membro");
    f.db.push(vec![
        rows(vec![evento("PUBLICADO", "2026-12-20T10:00")]),
        rows(vec![row(&[("total", 1.into())])]),
    ]);
    let res = enviar(&f, "Membro", pedir(Method::Get, "/api/inscricoes"));
    assert_eq!(res.body_json()["total"], 1);
    assert_eq!(
        res.body_json()["items"][0]["titulo"],
        "Conferência de Jovens"
    );
    assert_eq!(f.db.calls.borrow()[1].stmts[0].args[2], DbValue::from(EU));

    let f = preparar("Membro");
    let res = enviar(&f, "Membro", pedir(Method::Get, "/api/inscricoes"));
    assert_eq!(res.body_json()["total"], 0);
}

//! Comunicados (spec `comunicados`).

use chrono::Duration;
use futures_executor::block_on;
use genova_core::application::comunicados::rotina_diaria;
use genova_core::application::ports::{DbError, DbValue, ObjectStorePort, Row};
use genova_core::domain::comunicados::{MAX_IMAGEM_BYTES, situacao};
use genova_core::domain::shared::DEFAULT_CHURCH_ID;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{CallKind, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const ID: &str = "01930000-0000-7000-8000-000000000501";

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

fn get(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Get, path)
}

fn post(path: &str, corpo: &Value) -> HttpRequest {
    HttpRequest::new(Method::Post, path).json_body(corpo)
}

fn put(path: &str, corpo: &Value) -> HttpRequest {
    HttpRequest::new(Method::Put, path).json_body(corpo)
}

fn comunicado(
    estado: &str,
    publica: Option<&str>,
    expira: Option<&str>,
    imagem: Option<&str>,
) -> Row {
    let opcional = |v: Option<&str>| v.map_or(DbValue::Null, DbValue::from);
    row(&[
        ("id", ID.into()),
        ("titulo", "Culto de Natal".into()),
        ("conteudo", "<script>alert(1)</script>".into()),
        ("imagem_key", opcional(imagem)),
        ("estado", estado.into()),
        ("publica_em", opcional(publica)),
        ("expira_em", opcional(expira)),
    ])
}

fn imagem() -> String {
    format!("comunicados/{DEFAULT_CHURCH_ID}/figura.png")
}

fn guardar(f: &Fakes, key: &str, tipo: &str) {
    block_on(f.storage.put(key, tipo, vec![1, 2, 3])).expect("storage");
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

#[test]
fn membro_lista_somente_publicados_e_vigentes() {
    let f = preparar("Membro");
    f.db.push(vec![
        rows(vec![comunicado(
            "PUBLICADO",
            Some("2026-12-10"),
            None,
            Some("chave"),
        )]),
        rows(vec![row(&[("total", 1.into())])]),
    ]);
    let res = enviar(&f, "Membro", get("/api/comunicados"));
    assert_eq!(res.status, 200);
    let body = res.body_json();
    assert_eq!(body["total"], 1);
    assert_eq!(body["items"][0]["situacao"], "PUBLICADO");
    assert_eq!(body["items"][0]["novo"], true);
    assert!(body["items"][0].get("imagem_key").is_none());
    // O recorte vai na própria query: gestão desligada e data de hoje.
    let calls = f.db.calls.borrow();
    assert_eq!(calls[1].kind, CallKind::Batch);
    assert_eq!(calls[1].stmts[0].args[1], DbValue::Integer(0));
    assert_eq!(calls[1].stmts[0].args[2], DbValue::from("2026-12-14"));
    drop(calls);

    let f = preparar("Membro");
    let res = enviar(&f, "Membro", get("/api/comunicados"));
    assert_eq!(res.body_json()["total"], 0);
}

#[test]
fn detalhe_traz_url_da_imagem_e_oculta_o_que_nao_pode_ser_visto() {
    let f = preparar("Secretaria");
    f.db.push_rows(vec![comunicado(
        "PUBLICADO",
        Some("2026-11-01"),
        None,
        Some(&imagem()),
    )]);
    let res = enviar(&f, "Secretaria", get(&format!("/api/comunicados/{ID}")));
    let body = res.body_json();
    assert_eq!(res.status, 200);
    assert_eq!(body["imagem_key"], imagem());
    assert!(
        body["imagem_url"]
            .as_str()
            .is_some_and(|u| u.starts_with("/api/_local-storage/comunicados/"))
    );
    assert_eq!(body["novo"], false);
    assert_eq!(body["conteudo"], "<script>alert(1)</script>");

    let f = preparar("Membro");
    f.db.push_rows(vec![comunicado(
        "PUBLICADO",
        Some("2026-12-14"),
        None,
        None,
    )]);
    let res = enviar(&f, "Membro", get(&format!("/api/comunicados/{ID}")));
    assert!(res.body_json().get("imagem_url").is_none());

    let f = preparar("Membro");
    let res = enviar(&f, "Membro", get(&format!("/api/comunicados/{ID}")));
    assert_eq!(res.status, 404);
    let f = preparar("Membro");
    assert_eq!(enviar(&f, "Membro", get("/api/comunicados/x")).status, 404);
}

#[test]
fn membro_nao_cria_comunicado() {
    let f = preparar("Membro");
    let corpo = json!({ "titulo": "Aviso", "conteudo": "Texto" });
    assert_eq!(
        enviar(&f, "Membro", post("/api/comunicados", &corpo)).status,
        403
    );
}

#[test]
fn criacao_grava_rascunho_ou_publicado_com_auditoria() {
    let f = preparar("Secretaria");
    let corpo = json!({ "titulo": "  Culto   de Natal ", "conteudo": " Venha ", "validade": "" });
    let res = enviar(&f, "Secretaria", post("/api/comunicados", &corpo));
    assert_eq!(res.status, 201);
    let calls = f.db.calls.borrow();
    let tx = &calls[1];
    assert_eq!(tx.kind, CallKind::Transaction);
    assert_eq!(tx.stmts[0].args[2], DbValue::from("Culto de Natal"));
    assert_eq!(tx.stmts[0].args[5], DbValue::from("RASCUNHO"));
    assert_eq!(tx.stmts[0].args[6], DbValue::Null);
    assert_eq!(tx.stmts[1].args[3], DbValue::from("comunicado.criar"));
    drop(calls);

    let f = preparar("Admin");
    guardar(&f, &imagem(), "image/png");
    let corpo = json!({
        "titulo": "Culto de Natal", "conteudo": "Venha", "publicar": true,
        "validade": "2026-12-25", "imagem_key": imagem()
    });
    let res = enviar(&f, "Admin", post("/api/comunicados", &corpo));
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    let calls = f.db.calls.borrow();
    assert_eq!(calls[1].stmts[0].args[5], DbValue::from("PUBLICADO"));
    assert_eq!(calls[1].stmts[0].args[6], DbValue::from("2026-12-14"));
}

#[test]
fn dados_invalidos_indicam_o_campo() {
    let f = preparar("Admin");
    let corpo = json!({ "data_publicacao": "ontem", "validade": "amanha" });
    let res = enviar(&f, "Admin", post("/api/comunicados", &corpo));
    assert_eq!(res.status, 422);
    assert_eq!(
        campos(&res),
        [
            "ERR_TITULO_INVALIDO",
            "ERR_CONTEUDO_INVALIDO",
            "ERR_DATA_INVALIDA",
            "ERR_VALIDADE_INVALIDA"
        ]
    );

    // Validade antes da publicação.
    let f = preparar("Admin");
    let corpo = json!({
        "titulo": "Aviso", "conteudo": "Texto",
        "data_publicacao": "2026-12-20", "validade": "2026-12-19"
    });
    let res = enviar(&f, "Admin", post("/api/comunicados", &corpo));
    assert_eq!(campos(&res), ["ERR_VALIDADE_INVALIDA"]);

    // Publicar com validade já vencida.
    let f = preparar("Admin");
    let corpo = json!({
        "titulo": "Aviso", "conteudo": "Texto", "publicar": true,
        "data_publicacao": "2026-12-01", "validade": "2026-12-02"
    });
    let res = enviar(&f, "Admin", post("/api/comunicados", &corpo));
    assert_eq!(campos(&res), ["ERR_VALIDADE_INVALIDA"]);
}

#[test]
fn imagem_precisa_ser_da_igreja_e_ter_sido_enviada() {
    let pdf = format!("comunicados/{DEFAULT_CHURCH_ID}/doc.pdf");
    for key in [
        "comunicados/outra/figura.png".to_string(),
        imagem(),
        pdf.clone(),
    ] {
        let f = preparar("Admin");
        guardar(&f, &pdf, "application/pdf");
        let corpo = json!({ "titulo": "Aviso", "conteudo": "Texto", "imagem_key": key });
        let res = enviar(&f, "Admin", post("/api/comunicados", &corpo));
        assert_eq!(campos(&res), ["ERR_IMAGEM_INVALIDA"], "{key}");
    }
}

#[test]
fn edicao_mantem_a_data_do_publicado() {
    let f = preparar("Admin");
    f.db.push_rows(vec![comunicado(
        "PUBLICADO",
        Some("2026-12-01"),
        None,
        None,
    )]);
    let corpo = json!({ "titulo": "Aviso novo", "conteudo": "Texto" });
    let res = enviar(&f, "Admin", put(&format!("/api/comunicados/{ID}"), &corpo));
    assert_eq!(res.status, 204);
    let calls = f.db.calls.borrow();
    assert_eq!(calls[2].stmts[0].args[3], DbValue::from("2026-12-01"));
    assert!(calls[2].stmts[1].sql.contains("WHERE changes() = 1"));
    drop(calls);

    // Imagem trocada é conferida; a mesma imagem não é conferida de novo.
    let f = preparar("Admin");
    f.db.push_rows(vec![comunicado("RASCUNHO", None, None, None)]);
    let corpo = json!({ "titulo": "Aviso", "conteudo": "Texto", "imagem_key": imagem() });
    let res = enviar(&f, "Admin", put(&format!("/api/comunicados/{ID}"), &corpo));
    assert_eq!(campos(&res), ["ERR_IMAGEM_INVALIDA"]);

    let f = preparar("Admin");
    f.db.push_rows(vec![comunicado("RASCUNHO", None, None, Some(&imagem()))]);
    let res = enviar(&f, "Admin", put(&format!("/api/comunicados/{ID}"), &corpo));
    assert_eq!(res.status, 204);

    let f = preparar("Admin");
    let res = enviar(&f, "Admin", put(&format!("/api/comunicados/{ID}"), &corpo));
    assert_eq!(res.status, 404);
}

#[test]
fn publicar_e_retirar_respeitam_o_estado() {
    let publicacao = format!("/api/comunicados/{ID}/publicacao");
    let retirada = format!("/api/comunicados/{ID}/retirada");
    for (path, estado, acao) in [
        (&publicacao, "RASCUNHO", "comunicado.publicar"),
        (&retirada, "PUBLICADO", "comunicado.retirar"),
    ] {
        let f = preparar("Admin");
        f.db.push_rows(vec![comunicado(estado, None, None, None)]);
        f.db.push(vec![affected(1), affected(1)]);
        let res = enviar(&f, "Admin", post(path, &json!({})));
        assert_eq!(res.status, 204, "{path}");
        assert_eq!(f.db.calls.borrow()[2].stmts[1].args[3], DbValue::from(acao));

        let f = preparar("Admin");
        f.db.push_rows(vec![comunicado(estado, None, None, None)]);
        let res = enviar(&f, "Admin", post(path, &json!({})));
        assert_eq!(res.status, 409);
        assert_eq!(res.body_json()["code"], "ERR_COMUNICADO_ESTADO");

        let f = preparar("Admin");
        assert_eq!(enviar(&f, "Admin", post(path, &json!({}))).status, 404);
    }

    let f = preparar("Admin");
    f.db.push_rows(vec![comunicado("RETIRADO", None, Some("2026-12-01"), None)]);
    let res = enviar(&f, "Admin", post(&publicacao, &json!({})));
    assert_eq!(campos(&res), ["ERR_VALIDADE_INVALIDA"]);

    let f = preparar("Admin");
    f.db.push_rows(vec![comunicado("RASCUNHO", None, None, None)]);
    f.db.push_err(DbError::Unavailable);
    assert_eq!(
        enviar(&f, "Admin", post(&publicacao, &json!({}))).status,
        503
    );
}

#[test]
fn url_de_envio_aceita_somente_imagens_pequenas() {
    let f = preparar("Admin");
    let corpo = json!({ "content_type": "image/webp", "tamanho_bytes": 1024 });
    let res = enviar(
        &f,
        "Admin",
        post("/api/comunicados/imagens/url-upload", &corpo),
    );
    assert_eq!(res.status, 200);
    let key = res.body_json()["key"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        key.starts_with(&format!("comunicados/{DEFAULT_CHURCH_ID}/")) && key.ends_with(".webp")
    );

    for (tipo, tamanho, erro) in [
        ("image/svg+xml", 10, "ERR_IMAGEM_TIPO"),
        ("image/jpeg", MAX_IMAGEM_BYTES + 1, "ERR_IMAGEM_TAMANHO"),
    ] {
        let f = preparar("Admin");
        let corpo = json!({ "content_type": tipo, "tamanho_bytes": tamanho });
        let res = enviar(
            &f,
            "Admin",
            post("/api/comunicados/imagens/url-upload", &corpo),
        );
        assert_eq!(campos(&res), [erro]);
    }
}

#[test]
fn situacao_combina_estado_e_datas() {
    let hoje = "2026-12-14";
    assert_eq!(situacao("RASCUNHO", None, None, hoje), "RASCUNHO");
    assert_eq!(situacao("RETIRADO", None, None, hoje), "RETIRADO");
    assert_eq!(
        situacao("PUBLICADO", Some(hoje), Some("2026-12-13"), hoje),
        "EXPIRADO"
    );
    assert_eq!(
        situacao("PUBLICADO", Some("2026-12-15"), None, hoje),
        "AGENDADO"
    );
    assert_eq!(
        situacao("PUBLICADO", Some(hoje), Some(hoje), hoje),
        "PUBLICADO"
    );
}

#[test]
fn rotina_remove_somente_imagens_antigas_sem_uso() {
    let f = fakes();
    let usada = imagem();
    let orfa = format!("comunicados/{DEFAULT_CHURCH_ID}/orfa.png");
    assert_eq!(block_on(rotina_diaria(&f.state)), Ok(0));
    guardar(&f, &usada, "image/png");
    guardar(&f, &orfa, "image/png");
    f.clock.advance(Duration::hours(25));
    f.db.push_rows(vec![row(&[("imagem_key", usada.as_str().into())])]);
    assert_eq!(block_on(rotina_diaria(&f.state)), Ok(1));
    assert_eq!(f.storage.objetos.borrow().len(), 1);
    assert!(f.storage.objetos.borrow().contains_key(&usada));
}

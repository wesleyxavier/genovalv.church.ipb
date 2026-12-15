//! Escalas: validação, regra de conflito, alcance do líder, substituição, vínculos e pacote.

use futures_executor::block_on;
use genova_core::application::ports::{DbError, DbValue, QueryResult, Row};
use genova_core::domain::escalas::{
    ConflitoEscalaPolicy, CultoEntrada, DadosCulto, DadosItem, ItemEntrada, Papel,
    validar_ministerio,
};
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method, decodificar_segmento};
use genova_core::testing::{CallKind, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const CULTO: &str = "01930000-0000-7000-8000-000000000401";
const ITEM: &str = "01930000-0000-7000-8000-000000000501";
const PESSOA: &str = "01930000-0000-7000-8000-000000000201";
const OUTRA: &str = "01930000-0000-7000-8000-000000000202";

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
    if let Some((caminho, query)) = path.split_once('?') {
        req.path = caminho.to_string();
        let (nome, valor) = query.split_once('=').expect("query");
        req = req.query_value(nome, valor);
    }
    if let Some(body) = body {
        req = req.json_body(&body);
    }
    block_on(App::new(f.state.clone()).handle(req))
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn linha_culto() -> Row {
    row(&[
        ("id", CULTO.into()),
        ("titulo", "Culto da Noite".into()),
        ("data_culto", "2026-12-20".into()),
        ("horario_inicio", "19:00".into()),
        ("horario_fim", "20:30".into()),
    ])
}

fn linha_item(culto: &str) -> Row {
    row(&[
        ("id", ITEM.into()),
        ("culto_id", culto.into()),
        ("ministerio", "Louvor".into()),
        ("funcao", "Voz".into()),
        ("membro_id", PESSOA.into()),
        ("nome", "Exemplo 10".into()),
        ("confirmado", DbValue::Integer(1)),
    ])
}

fn consulta_de_cultos() -> Vec<QueryResult> {
    vec![
        rows(vec![row(&[("total", DbValue::Integer(1))])]),
        rows(vec![linha_culto()]),
        rows(vec![linha_item(CULTO), linha_item("outro")]),
    ]
}

fn item_gravado() -> Vec<QueryResult> {
    vec![rows(vec![row(&[
        ("culto_id", CULTO.into()),
        ("ministerio", "Louvor".into()),
        ("funcao", "Voz".into()),
        ("membro_id", PESSOA.into()),
        ("confirmado", DbValue::Integer(0)),
    ])])]
}

fn existe() -> Vec<QueryResult> {
    vec![rows(vec![row(&[("id", CULTO.into())])])]
}

fn lider() -> Vec<QueryResult> {
    vec![rows(vec![row(&[("membro_id", EU.into())])])]
}

fn conflitado() -> Vec<QueryResult> {
    vec![
        affected(0),
        rows(vec![row(&[
            ("pessoa", "Exemplo 10".into()),
            ("culto", "Culto da Noite".into()),
            ("ministerio", "Louvor".into()),
            ("horario_inicio", "19:00".into()),
            ("horario_fim", "20:30".into()),
        ])]),
    ]
}

#[test]
fn culto_e_item_validam_campos() {
    let entrada = |titulo: &str, data: &str, inicio: &str, fim: &str| CultoEntrada {
        titulo: titulo.into(),
        data_culto: data.into(),
        horario_inicio: inicio.into(),
        horario_fim: fim.into(),
    };
    let ok = entrada("  Culto   Jovem ", "2026-12-20", "19:00", "20:00");
    assert_eq!(DadosCulto::validar(&ok).expect("ok").titulo, "Culto Jovem");

    let erro = DadosCulto::validar(&entrada("a", "x", "25:00", "9:00")).expect_err("422");
    assert_eq!(erro.fields.len(), 4);
    for fim in ["19:00", "18:00"] {
        let erro =
            DadosCulto::validar(&entrada("Culto", "2026-12-20", "19:00", fim)).expect_err("422");
        assert_eq!(erro.fields[0].code, "ERR_HORARIO_FIM_INVALIDO");
    }

    let erro = DadosItem::validar(&ItemEntrada::default()).expect_err("422");
    assert_eq!(erro.fields.len(), 3);
    assert_eq!(
        validar_ministerio(" Som  e Mídia ").expect("ok"),
        "Som e Mídia"
    );
    assert_eq!(validar_ministerio("x").expect_err("422").status, 422);

    assert!(ConflitoEscalaPolicy::sobrepoem(
        ("09:00", "11:00"),
        ("10:00", "12:00")
    ));
    assert!(!ConflitoEscalaPolicy::sobrepoem(
        ("09:00", "10:00"),
        ("10:00", "11:00")
    ));
    assert!(!ConflitoEscalaPolicy::sobrepoem(
        ("10:00", "11:00"),
        ("09:00", "10:00")
    ));
    assert_eq!(Papel::parse("lideres"), Some(Papel::Lider));
    assert_eq!(Papel::parse("membros"), Some(Papel::Equipe));
    assert_eq!(Papel::parse("outro"), None);
}

#[test]
fn caminho_codificado_e_decodificado() {
    assert_eq!(decodificar_segmento("Louvor").as_deref(), Some("Louvor"));
    assert_eq!(
        decodificar_segmento("Som%20e%20M%C3%ADdia").as_deref(),
        Some("Som e Mídia")
    );
    for ruim in ["a%2", "%zz", "%FF"] {
        assert_eq!(decodificar_segmento(ruim), None, "{ruim}");
    }
}

#[test]
fn listar_e_obter_cultos_com_itens() {
    for (path, filtro) in [
        ("/api/cultos", "data_culto >= ?"),
        ("/api/cultos?periodo=proximos", "data_culto >= ?"),
        ("/api/cultos?periodo=anteriores", "data_culto < ?"),
    ] {
        let f = preparar("Membro");
        f.db.push(consulta_de_cultos());
        let corpo = enviar(&f, "Membro", Method::Get, path, None).body_json();
        assert_eq!(corpo["total"], 1);
        assert_eq!(corpo["items"][0]["itens"].as_array().map(Vec::len), Some(1));
        assert_eq!(corpo["items"][0]["itens"][0]["confirmado"], true);
        assert!(f.db.calls.borrow()[1].stmts[1].sql.contains(filtro));
    }
    let f = preparar("Membro");
    let res = enviar(&f, "Membro", Method::Get, "/api/cultos?periodo=x", None);
    assert_eq!(res.status, 422);

    let f = preparar("Membro");
    let corpo = enviar(&f, "Membro", Method::Get, "/api/cultos", None).body_json();
    assert_eq!(corpo["total"], 0);

    let path = format!("/api/cultos/{CULTO}/escalas");
    let f = preparar("Membro");
    f.db.push(consulta_de_cultos());
    let res = enviar(&f, "Membro", Method::Get, &path, None);
    assert_eq!(res.body_json()["titulo"], "Culto da Noite");
    let f = preparar("Membro");
    assert_eq!(enviar(&f, "Membro", Method::Get, &path, None).status, 404);
    let f = preparar("Membro");
    let res = enviar(&f, "Membro", Method::Get, "/api/cultos/x/escalas", None);
    assert_eq!(res.status, 404);

    let f = preparar("Membro");
    f.db.push(consulta_de_cultos());
    let res = enviar(
        &f,
        "Membro",
        Method::Get,
        "/api/escalas/offline-pacote",
        None,
    );
    assert_eq!(res.body_json()["hoje"], "2026-12-14");
    assert_eq!(res.body_json()["cultos"][0]["id"], CULTO);
    assert_eq!(
        f.db.calls.borrow()[1].stmts[1].args[1],
        DbValue::from("2026-12-07")
    );
}

#[test]
fn criar_atualizar_e_excluir_culto() {
    let corpo = json!({ "titulo": "Culto", "data_culto": "2026-12-20", "horario_inicio": "19:00", "horario_fim": "20:00" });
    let f = preparar("Secretaria");
    let res = enviar(
        &f,
        "Secretaria",
        Method::Post,
        "/api/cultos",
        Some(corpo.clone()),
    );
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    let f = preparar("LiderMinisterio");
    let res = enviar(
        &f,
        "LiderMinisterio",
        Method::Post,
        "/api/cultos",
        Some(corpo.clone()),
    );
    assert_eq!(res.status, 403);

    let path = format!("/api/cultos/{CULTO}");
    let f = preparar("Admin");
    f.db.push(vec![affected(1)]);
    let res = enviar(&f, "Admin", Method::Put, &path, Some(corpo.clone()));
    assert_eq!(res.status, 204);
    let f = preparar("Admin");
    f.db.push(conflitado());
    let res = enviar(&f, "Admin", Method::Put, &path, Some(corpo.clone()));
    assert_eq!(res.status, 409);
    assert_eq!(res.body_json()["params"]["pessoa"], "Exemplo 10");
    let f = preparar("Admin");
    let res = enviar(&f, "Admin", Method::Put, &path, Some(corpo));
    assert_eq!(res.status, 404);

    let f = preparar("Admin");
    f.db.push(vec![affected(1)]);
    assert_eq!(enviar(&f, "Admin", Method::Delete, &path, None).status, 204);
    let f = preparar("Admin");
    f.db.push(vec![affected(0)]);
    f.db.push(existe());
    let res = enviar(&f, "Admin", Method::Delete, &path, None);
    assert_eq!(codigo(&res), "ERR_CULTO_COM_ESCALA");
    let f = preparar("Admin");
    assert_eq!(enviar(&f, "Admin", Method::Delete, &path, None).status, 404);
}

#[test]
fn escalar_respeita_o_ministerio_e_o_conflito() {
    let path = format!("/api/cultos/{CULTO}/escalas");
    let corpo = json!({ "ministerio": "Louvor", "funcao": "Voz", "membro_id": PESSOA });
    let post =
        |f: &Fakes, perfil: &str| enviar(f, perfil, Method::Post, &path, Some(corpo.clone()));

    let f = preparar("Admin");
    f.db.push(existe());
    f.db.push(vec![affected(1)]);
    assert_eq!(post(&f, "Admin").status, 201);
    assert_eq!(f.db.calls.borrow()[2].kind, CallKind::Transaction);

    let f = preparar("LiderMinisterio");
    f.db.push(lider());
    f.db.push(existe());
    f.db.push(vec![affected(1)]);
    assert_eq!(post(&f, "LiderMinisterio").status, 201);

    let f = preparar("LiderMinisterio");
    assert_eq!(post(&f, "LiderMinisterio").status, 403);

    let f = preparar("Admin");
    assert_eq!(post(&f, "Admin").status, 404);

    let f = preparar("Admin");
    f.db.push(existe());
    f.db.push(conflitado());
    let res = post(&f, "Admin");
    assert_eq!(codigo(&res), "ERR_CONFLITO_ESCALA");
    assert_eq!(res.body_json()["params"]["culto"], "Culto da Noite");

    let f = preparar("Admin");
    f.db.push(existe());
    assert_eq!(codigo(&post(&f, "Admin")), "ERR_ESCALADO_INVALIDO");

    let f = preparar("Admin");
    f.db.push(existe());
    f.db.push_err(DbError::Unavailable);
    assert_eq!(post(&f, "Admin").status, 503);
}

#[test]
fn alterar_substituir_e_remover_item() {
    let path = format!("/api/escalas/{ITEM}");
    let troca = format!("/api/escalas/{ITEM}/substituicao");

    let f = preparar("Admin");
    f.db.push(item_gravado());
    let res = enviar(
        &f,
        "Admin",
        Method::Put,
        &path,
        Some(json!({ "confirmado": true })),
    );
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    let gravado = f.db.calls.borrow()[2].stmts[0].clone();
    assert_eq!(gravado.args[0], DbValue::from("Louvor"));
    assert_eq!(gravado.args[2], DbValue::Integer(1));

    // O líder não move o item para um ministério que não lidera.
    let f = preparar("LiderMinisterio");
    f.db.push(item_gravado());
    f.db.push(lider());
    let corpo = json!({ "ministerio": "Recepção", "funcao": "Porta" });
    let res = enviar(&f, "LiderMinisterio", Method::Put, &path, Some(corpo));
    assert_eq!(res.status, 403);

    for (method, caminho, corpo) in [
        (Method::Put, &path, Some(json!({}))),
        (Method::Delete, &path, None),
        (Method::Post, &troca, Some(json!({ "membro_id": OUTRA }))),
    ] {
        let f = preparar("LiderMinisterio");
        f.db.push(item_gravado());
        let res = enviar(&f, "LiderMinisterio", method, caminho, corpo.clone());
        assert_eq!(res.status, 404, "ministério alheio");
        let f = preparar("Admin");
        let res = enviar(&f, "Admin", method, caminho, corpo);
        assert_eq!(res.status, 404, "item inexistente");
    }

    let f = preparar("Admin");
    f.db.push(item_gravado());
    assert_eq!(enviar(&f, "Admin", Method::Delete, &path, None).status, 204);

    let substituir = |resposta: Option<Vec<QueryResult>>, pessoa: &str| {
        let f = preparar("Admin");
        f.db.push(item_gravado());
        if let Some(resposta) = resposta {
            f.db.push(resposta);
        }
        let corpo = json!({ "membro_id": pessoa });
        enviar(&f, "Admin", Method::Post, &troca, Some(corpo))
    };
    assert_eq!(substituir(Some(vec![affected(1)]), OUTRA).status, 204);
    assert_eq!(
        codigo(&substituir(Some(conflitado()), OUTRA)),
        "ERR_CONFLITO_ESCALA"
    );
    assert_eq!(codigo(&substituir(None, OUTRA)), "ERR_ESCALADO_INVALIDO");
    assert_eq!(codigo(&substituir(None, PESSOA)), "ERR_SUBSTITUTO_IGUAL");
    assert_eq!(codigo(&substituir(None, "x")), "ERR_ESCALADO_INVALIDO");
}

#[test]
fn candidatos_marcam_quem_esta_ocupado() {
    let path = format!("/api/cultos/{CULTO}/candidatos?ministerio=Louvor");
    let pessoa = |id: &str, equipe| {
        row(&[
            ("membro_id", id.into()),
            ("nome", "Pessoa Exemplo".into()),
            ("equipe", DbValue::Integer(equipe)),
        ])
    };
    let ocupacao = |id: &str, inicio: &str, fim: &str| {
        row(&[
            ("membro_id", id.into()),
            ("ministerio", "Som".into()),
            ("horario_inicio", inicio.into()),
            ("horario_fim", fim.into()),
        ])
    };
    let f = preparar("LiderMinisterio");
    f.db.push(lider());
    f.db.push(consulta_de_cultos());
    f.db.push(vec![
        rows(vec![pessoa(PESSOA, 1), pessoa(OUTRA, 0)]),
        rows(vec![
            ocupacao(PESSOA, "20:00", "21:00"),
            ocupacao(OUTRA, "08:00", "10:00"),
        ]),
    ]);
    let corpo = enviar(&f, "LiderMinisterio", Method::Get, &path, None).body_json();
    assert_eq!(corpo["items"][0]["ocupado"], "Som");
    assert_eq!(corpo["items"][0]["equipe"], true);
    assert_eq!(corpo["items"][1]["ocupado"], Value::Null);
    assert_eq!(f.db.calls.borrow()[3].stmts[0].args[2], DbValue::from(EU));

    let f = preparar("Admin");
    f.db.push(consulta_de_cultos());
    let corpo = enviar(&f, "Admin", Method::Get, &path, None).body_json();
    assert_eq!(corpo["items"], json!([]));
    assert_eq!(f.db.calls.borrow()[2].stmts[0].args[2], DbValue::Null);

    let f = preparar("LiderMinisterio");
    assert_eq!(
        enviar(&f, "LiderMinisterio", Method::Get, &path, None).status,
        403
    );
    let f = preparar("Admin");
    let sem = format!("/api/cultos/{CULTO}/candidatos");
    assert_eq!(enviar(&f, "Admin", Method::Get, &sem, None).status, 422);
}

#[test]
fn ministerios_e_vinculos() {
    let linha = |ministerio: &str, papel: Option<&str>| {
        row(&[
            ("ministerio", ministerio.into()),
            ("papel", papel.map(String::from).into()),
            ("membro_id", papel.map(|_| PESSOA.to_string()).into()),
            ("nome", papel.map(|_| "Exemplo 10".to_string()).into()),
        ])
    };
    let f = preparar("Admin");
    f.db.push_rows(vec![
        linha("Louvor", Some("lideres")),
        linha("louvor", Some("membros")),
        linha("Recepção", None),
    ]);
    let corpo = enviar(&f, "Admin", Method::Get, "/api/ministerios", None).body_json();
    assert_eq!(corpo["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(corpo["items"][0]["lideres"][0]["nome"], "Exemplo 10");
    assert_eq!(corpo["items"][0]["membros"][0]["membro_id"], PESSOA);
    assert_eq!(corpo["items"][1]["lideres"], json!([]));
    assert_eq!(f.db.calls.borrow()[1].stmts[0].args[1], DbValue::Null);

    let f = preparar("LiderMinisterio");
    enviar(&f, "LiderMinisterio", Method::Get, "/api/ministerios", None);
    assert_eq!(f.db.calls.borrow()[1].stmts[0].args[1], DbValue::from(EU));

    let path = format!("/api/ministerios/Recep%C3%A7%C3%A3o/lideres/{PESSOA}");
    let f = preparar("Secretaria");
    f.db.push(vec![
        affected(1),
        rows(vec![row(&[("membro_id", PESSOA.into())])]),
    ]);
    assert_eq!(
        enviar(&f, "Secretaria", Method::Put, &path, None).status,
        204
    );
    assert_eq!(
        f.db.calls.borrow()[1].stmts[0].args[1],
        DbValue::from("Recepção")
    );

    let f = preparar("Secretaria");
    let res = enviar(&f, "Secretaria", Method::Put, &path, None);
    assert_eq!(codigo(&res), "ERR_ESCALADO_INVALIDO");

    let f = preparar("Admin");
    assert_eq!(enviar(&f, "Admin", Method::Delete, &path, None).status, 204);
    assert!(
        f.db.sql()
            .iter()
            .any(|s| s.starts_with("DELETE FROM ministerio_lideres"))
    );

    let f = preparar("LiderMinisterio");
    assert_eq!(
        enviar(&f, "LiderMinisterio", Method::Put, &path, None).status,
        403
    );

    for ruim in [
        format!("/api/ministerios/Louvor/outro/{PESSOA}"),
        format!("/api/ministerios/%FF/membros/{PESSOA}"),
        "/api/ministerios/Louvor/membros/x".to_string(),
    ] {
        let f = preparar("Admin");
        assert_eq!(
            enviar(&f, "Admin", Method::Put, &ruim, None).status,
            404,
            "{ruim}"
        );
    }
    let f = preparar("Admin");
    let curto = format!("/api/ministerios/x/membros/{PESSOA}");
    assert_eq!(enviar(&f, "Admin", Method::Put, &curto, None).status, 422);
    let f = preparar("Admin");
    assert_eq!(
        enviar(&f, "Admin", Method::Delete, &curto, None).status,
        422
    );
}

/// Coluna ausente na resposta do banco vira erro interno, nunca dado parcial.
#[test]
fn linha_inesperada_do_banco_e_erro_interno() {
    let ruim = || rows(vec![row(&[("x", DbValue::Null)])]);
    let total = || rows(vec![row(&[("total", DbValue::Integer(0))])]);
    let obter = format!("/api/cultos/{CULTO}/escalas");
    let item = format!("/api/escalas/{ITEM}");
    let candidatos = format!("/api/cultos/{CULTO}/candidatos?ministerio=Louvor");
    for (method, path, respostas) in [
        (Method::Get, &obter, vec![vec![total(), ruim()]]),
        (Method::Delete, &item, vec![vec![ruim()]]),
        (
            Method::Get,
            &candidatos,
            vec![consulta_de_cultos(), vec![ruim()]],
        ),
        (
            Method::Get,
            &candidatos,
            vec![consulta_de_cultos(), vec![rows(vec![]), ruim()]],
        ),
    ] {
        let f = preparar("Admin");
        for resposta in respostas {
            f.db.push(resposta);
        }
        let res = enviar(&f, "Admin", method, path, None);
        assert_eq!(res.status, 500, "{path}");
    }
}

#[test]
fn equipe_usa_a_propria_tabela() {
    let path = format!("/api/ministerios/Louvor/membros/{PESSOA}");
    let f = preparar("Admin");
    assert_eq!(enviar(&f, "Admin", Method::Delete, &path, None).status, 204);
    assert!(
        f.db.sql()
            .iter()
            .any(|s| s.starts_with("DELETE FROM ministerio_membros"))
    );
}

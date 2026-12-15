//! Financeiro: validações, repasse missionário, RBAC, estorno, ofertas, fechamento,
//! comprovantes e limpeza de órfãos.

use chrono::Duration;
use futures_executor::block_on;
use genova_core::application::financeiro::rotina_diaria;
use genova_core::application::ports::{DbError, DbValue, ObjectStorePort, QueryResult, Row};
use genova_core::domain::financeiro::{
    CalculoMissoesService, CompromissoEntrada, DadosCompromisso, DadosEstorno, DadosLancamento,
    EstornoEntrada, LancamentoEntrada, MesFechadoPolicy, UploadEntrada,
};
use genova_core::domain::shared::parse_utc;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{AGORA, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const IGREJA: &str = "01930000-0000-7000-8000-000000000001";
const FUNDO: &str = "01930000-0000-7000-8000-000000000003";
const ITEM: &str = "01930000-0000-7000-8000-000000000801";
const CHAVE: &str = "01930000-0000-7000-8000-000000000901";
const BASE: &str = "/api/financeiro";

fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", DbValue::Null),
    ])]);
    f
}

fn requisicao(perfil: &str, method: Method, path: &str, body: Option<Value>) -> HttpRequest {
    let mut req = HttpRequest::new(method, &format!("{BASE}{path}"))
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil);
    if let Some(body) = body {
        req = req.json_body(&body);
    }
    req
}

fn executar(f: &Fakes, req: HttpRequest) -> HttpResponse {
    block_on(App::new(f.state.clone()).handle(req))
}

fn enviar(
    f: &Fakes,
    perfil: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> HttpResponse {
    executar(f, requisicao(perfil, method, path, body))
}

/// Envio com `Idempotency-Key`: o claim e a conclusão também passam pelo banco.
fn idempotente(f: &Fakes, path: &str, body: Value) -> HttpResponse {
    f.db.push(vec![affected(0), affected(1)]);
    let req = requisicao("Tesouraria", Method::Post, path, Some(body))
        .header_value("idempotency-key", CHAVE);
    executar(f, req)
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn campo(res: &HttpResponse) -> String {
    res.body_json()["fields"][0]["code"]
        .as_str()
        .unwrap_or_default()
        .into()
}

fn lancamento() -> Value {
    json!({ "tipo": "ENTRADA", "fundo_id": FUNDO, "categoria": "DIZIMO",
            "descricao": "Entrada fictícia", "valor_centavos": 1500 })
}

fn int(v: i64) -> DbValue {
    DbValue::Integer(v)
}

#[test]
fn dominio_valida_entradas_e_calcula_o_repasse() {
    let agora = parse_utc(AGORA).expect("data");

    let erro = DadosLancamento::validar(&LancamentoEntrada::default(), agora).expect_err("422");
    assert_eq!(erro.fields.len(), 5);
    let ruim = LancamentoEntrada {
        competencia: Some("2027-01".into()),
        membro_id: Some("x".into()),
        comprovante_key: Some("a".into()),
        ..serde_json::from_value(lancamento()).expect("json")
    };
    let erro = DadosLancamento::validar(&ruim, agora).expect_err("422");
    let codigos: Vec<_> = erro.fields.iter().map(|f| f.code).collect();
    assert_eq!(
        codigos,
        [
            "ERR_COMPETENCIA_FUTURA",
            "ERR_CONTRIBUINTE_INVALIDO",
            "ERR_COMPROVANTE_INVALIDO"
        ]
    );
    for valor in [json!(0), json!(-1), json!(10.5), json!("10")] {
        let mut corpo = lancamento();
        corpo["valor_centavos"] = valor;
        let entrada = serde_json::from_value(corpo).expect("json");
        let erro = DadosLancamento::validar(&entrada, agora).expect_err("422");
        assert_eq!(erro.fields[0].code, "ERR_VALOR_INVALIDO");
    }
    let mut corpo = lancamento();
    corpo["membro_id"] = json!(EU);
    corpo["comprovante_key"] = json!("k");
    corpo["comprovante_sha256"] = json!("A".repeat(64));
    let entrada = serde_json::from_value(corpo).expect("json");
    let dados = DadosLancamento::validar(&entrada, agora).expect("ok");
    assert_eq!(dados.competencia.as_str(), "2026-12");
    assert_eq!(dados.anexo.expect("anexo").sha256, "a".repeat(64));

    // Virada de mês: 01/01 01:00 UTC ainda é dezembro em São Paulo.
    let virada = parse_utc("2027-01-01T01:00:00Z").expect("data");
    let competencia = MesFechadoPolicy::competencia(Some(""), virada).expect("ok");
    assert_eq!(competencia.as_str(), "2026-12");
    let erro = MesFechadoPolicy::competencia(Some("2026"), virada).expect_err("422");
    assert_eq!(erro.fields[0].code, "ERR_COMPETENCIA_INVALIDA");

    let sem = EstornoEntrada::default();
    assert_eq!(
        DadosEstorno::validar(&sem, agora).expect_err("422").fields[0].code,
        "ERR_JUSTIFICATIVA_OBRIGATORIA"
    );
    let futura = EstornoEntrada {
        justificativa: "erro de digitação".into(),
        competencia: Some("2027-01".into()),
    };
    assert!(DadosEstorno::validar(&futura, agora).is_err());

    let erro = DadosCompromisso::validar(&CompromissoEntrada::default()).expect_err("422");
    assert_eq!(erro.fields.len(), 3);

    for (tipo, tamanho, erros) in [
        ("text/html", 0, 2),
        ("image/png", 5 * 1024 * 1024 + 1, 1),
        ("x", 1, 1),
    ] {
        let entrada = UploadEntrada {
            content_type: tipo.into(),
            tamanho_bytes: tamanho,
        };
        assert_eq!(entrada.validar().expect_err("422").fields.len(), erros);
    }

    let calcular = CalculoMissoesService::calcular;
    let falta = calcular(300_000, 250_000);
    assert_eq!(
        (
            falta.complemento_caixa_geral_centavos,
            falta.saldo_fundo_missoes_centavos
        ),
        (50_000, 0)
    );
    let sobra = calcular(300_000, 350_000);
    assert_eq!(
        (
            sobra.complemento_caixa_geral_centavos,
            sobra.saldo_fundo_missoes_centavos
        ),
        (0, 50_000)
    );
    assert_eq!(calcular(0, -10).complemento_caixa_geral_centavos, 10);
    assert_eq!(calcular(0, 0).complemento_caixa_geral_centavos, 0);
}

#[test]
fn matriz_protege_cada_rota() {
    let id = format!("/lancamentos/{ITEM}");
    let negadas = [
        ("Secretaria", Method::Get, "/lancamentos".to_string()),
        ("Secretaria", Method::Post, "/lancamentos".to_string()),
        ("Secretaria", Method::Post, format!("{id}/estorno")),
        ("Secretaria", Method::Get, format!("{id}/comprovante")),
        (
            "Secretaria",
            Method::Post,
            "/comprovantes/url-upload".to_string(),
        ),
        ("Secretaria", Method::Get, "/compromissos".to_string()),
        ("Secretaria", Method::Get, "/ofertas-ebd".to_string()),
        ("Secretaria", Method::Post, "/fechamentos".to_string()),
        ("Membro", Method::Get, "/balancete".to_string()),
        ("ProfessorEBD", Method::Get, "/fundos".to_string()),
    ];
    for (perfil, method, path) in negadas {
        let f = preparar(perfil);
        let res = enviar(&f, perfil, method, &path, None);
        assert_eq!(res.status, 403, "{perfil} {path}");
        assert_eq!(f.db.calls.borrow().len(), 1, "{path}");
    }
}

#[test]
fn lancamento_exige_chave_e_fundo_da_igreja() {
    let f = preparar("Tesouraria");
    let res = enviar(
        &f,
        "Tesouraria",
        Method::Post,
        "/lancamentos",
        Some(lancamento()),
    );
    assert_eq!(codigo(&res), "ERR_IDEMPOTENCY_KEY_INVALIDA");

    // Ordem das respostas: autenticação, claim e `INSERT`.
    let f = preparar("Tesouraria");
    f.db.push(vec![affected(0), affected(1)]);
    f.db.push(vec![affected(1)]);
    let req = requisicao(
        "Tesouraria",
        Method::Post,
        "/lancamentos",
        Some(lancamento()),
    )
    .header_value("idempotency-key", CHAVE);
    assert_eq!(executar(&f, req).status, 201);

    let f = preparar("Tesouraria");
    let res = idempotente(&f, "/lancamentos", lancamento());
    assert_eq!(
        (res.status, campo(&res).as_str()),
        (422, "ERR_FUNDO_INVALIDO")
    );

    // Contribuinte de outra igreja: o `INSERT` não grava nada.
    let f = preparar("Tesouraria");
    let mut corpo = lancamento();
    corpo["membro_id"] = IGREJA.into();
    assert_eq!(idempotente(&f, "/lancamentos", corpo).status, 422);

    let f = preparar("Tesouraria");
    f.db.push(vec![affected(0), affected(1)]);
    f.db.push_err(DbError::Trigger("ERR_COMPETENCIA_FECHADA".into()));
    let req = requisicao(
        "Tesouraria",
        Method::Post,
        "/lancamentos",
        Some(lancamento()),
    )
    .header_value("idempotency-key", CHAVE);
    let res = executar(&f, req);
    assert_eq!(
        (res.status, codigo(&res).as_str()),
        (409, "ERR_COMPETENCIA_FECHADA")
    );
}

#[test]
fn comprovante_url_anexo_e_download() {
    let f = preparar("Tesouraria");
    let res = enviar(
        &f,
        "Tesouraria",
        Method::Post,
        "/comprovantes/url-upload",
        Some(json!({ "content_type": "application/pdf", "tamanho_bytes": 3 })),
    );
    let corpo = res.body_json();
    let key = corpo["key"].as_str().expect("key").to_string();
    assert!(key.starts_with(&format!("comprovantes/{IGREJA}/")) && key.ends_with(".pdf"));
    assert!(corpo["url"].as_str().expect("url").contains(&key));
    assert_eq!(corpo["expira_em"], "2026-12-14T12:05:00Z");

    let hash: String = Sha256::digest(b"abc")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let anexar = |f: &Fakes, key: &str, sha: &str| {
        let mut corpo = lancamento();
        corpo["comprovante_key"] = json!(key);
        corpo["comprovante_sha256"] = json!(sha);
        idempotente(f, "/lancamentos", corpo)
    };
    let guardar = |f: &Fakes, key: &str, tipo: &str| {
        block_on(f.storage.put(key, tipo, b"abc".to_vec())).expect("put");
    };

    // Arquivo ausente, hash divergente, tipo trocado e chave de outra igreja.
    let f = preparar("Tesouraria");
    assert_eq!(campo(&anexar(&f, &key, &hash)), "ERR_COMPROVANTE_INVALIDO");
    let f = preparar("Tesouraria");
    guardar(&f, &key, "application/pdf");
    let res = anexar(&f, &key, &"0".repeat(64));
    assert_eq!(
        (res.status, campo(&res).as_str()),
        (422, "ERR_COMPROVANTE_INVALIDO")
    );
    let f = preparar("Tesouraria");
    guardar(&f, &key, "text/html");
    assert_eq!(anexar(&f, &key, &hash).status, 422);
    let f = preparar("Tesouraria");
    let alheia = "comprovantes/01930000-0000-7000-8000-00000000000f/a.pdf";
    guardar(&f, alheia, "application/pdf");
    assert_eq!(anexar(&f, alheia, &hash).status, 422);
    assert!(
        f.db.sql()
            .iter()
            .all(|s| !s.contains("lancamentos_financeiros"))
    );

    let f = preparar("Tesouraria");
    guardar(&f, &key, "application/pdf");
    f.db.push(vec![affected(0), affected(1)]);
    f.db.push(vec![affected(1)]);
    let mut corpo = lancamento();
    corpo["comprovante_key"] = json!(key);
    corpo["comprovante_sha256"] = json!(hash);
    let req = requisicao("Tesouraria", Method::Post, "/lancamentos", Some(corpo))
        .header_value("idempotency-key", CHAVE);
    assert_eq!(executar(&f, req).status, 201);

    let path = format!("/lancamentos/{ITEM}/comprovante");
    let baixar = |linhas: Vec<Row>| {
        let f = preparar("Admin");
        f.db.push_rows(linhas);
        enviar(&f, "Admin", Method::Get, &path, None)
    };
    let res = baixar(vec![row(&[("comprovante_key", key.clone().into())])]);
    assert!(res.body_json()["url"].as_str().expect("url").contains(&key));
    let sem = vec![row(&[("comprovante_key", DbValue::Null)])];
    assert_eq!(baixar(sem).status, 404);
    assert_eq!(baixar(vec![]).status, 404);
    let f = preparar("Admin");
    let res = enviar(&f, "Admin", Method::Get, "/lancamentos/x/comprovante", None);
    assert_eq!(res.status, 404);
}

#[test]
fn estorno_unico_e_nunca_de_estorno() {
    let path = format!("/lancamentos/{ITEM}/estorno");
    let corpo = json!({ "justificativa": "Valor digitado errado" });
    let estornar = |respostas: Vec<QueryResult>| {
        let f = preparar("Tesouraria");
        f.db.push(vec![affected(0), affected(1)]);
        f.db.push(respostas);
        let req = requisicao("Tesouraria", Method::Post, &path, Some(corpo.clone()))
            .header_value("idempotency-key", CHAVE);
        executar(&f, req)
    };
    let origem = |tipo: &str, competencia: &str| {
        rows(vec![row(&[
            ("tipo", tipo.into()),
            ("competencia", competencia.into()),
        ])])
    };

    assert_eq!(estornar(vec![affected(1)]).status, 201);
    assert_eq!(estornar(vec![affected(0)]).status, 404);
    let res = estornar(vec![affected(0), origem("ESTORNO", "2026-12")]);
    assert_eq!(
        (res.status, codigo(&res).as_str()),
        (422, "ERR_ESTORNO_DE_ESTORNO")
    );
    let res = estornar(vec![affected(0), origem("ENTRADA", "2026-12")]);
    assert_eq!(
        (res.status, codigo(&res).as_str()),
        (409, "ERR_LANCAMENTO_JA_ESTORNADO")
    );
    let res = estornar(vec![affected(0), origem("ENTRADA", "2027-01")]);
    assert_eq!(
        (res.status, codigo(&res).as_str()),
        (422, "ERR_COMPETENCIA_INVALIDA")
    );
}

fn linha_lancamento() -> Row {
    row(&[
        ("id", ITEM.into()),
        ("competencia", "2026-12".into()),
        ("tipo", "ENTRADA".into()),
        ("categoria", "DIZIMO".into()),
        ("descricao", "Entrada fictícia".into()),
        ("valor_centavos", int(1500)),
        ("fundo_id", FUNDO.into()),
        ("fundo_nome", "Fundo Geral".into()),
        ("membro_nome", DbValue::Null),
        ("autor_nome", "Exemplo".into()),
        ("created_at", AGORA.into()),
        ("estorno_de", DbValue::Null),
        ("tipo_original", DbValue::Null),
        ("estornado", int(0)),
        ("tem_comprovante", int(1)),
    ])
}

#[test]
fn leituras_de_fundos_lancamentos_compromissos_e_ofertas() {
    let f = preparar("Secretaria");
    f.db.push_rows(vec![row(&[
        ("id", FUNDO.into()),
        ("codigo", "GERAL".into()),
        ("nome", "Fundo Geral".into()),
    ])]);
    let res = enviar(&f, "Secretaria", Method::Get, "/fundos", None);
    assert_eq!(res.body_json()["items"][0]["codigo"], "GERAL");

    let f = preparar("Tesouraria");
    f.db.push(vec![
        rows(vec![row(&[("total", int(1))])]),
        rows(vec![linha_lancamento()]),
    ]);
    let req = requisicao("Tesouraria", Method::Get, "/lancamentos", None)
        .query_value("tipo", "ENTRADA")
        .query_value("fundo_id", "");
    let corpo = executar(&f, req).body_json();
    assert_eq!(
        (
            corpo["total"].as_i64(),
            corpo["items"][0]["tem_comprovante"].as_bool()
        ),
        (Some(1), Some(true))
    );
    let args = f.db.calls.borrow()[1].stmts[0].args.clone();
    assert_eq!(args[1], DbValue::from("2026-12"));
    assert_eq!(
        (&args[2], &args[4]),
        (&DbValue::Null, &DbValue::from("ENTRADA"))
    );

    let f = preparar("Admin");
    let corpo = enviar(&f, "Admin", Method::Get, "/lancamentos", None).body_json();
    assert_eq!(corpo["total"], 0);
    for query in [("competencia", "x"), ("page", "0")] {
        let f = preparar("Admin");
        let req =
            requisicao("Admin", Method::Get, "/lancamentos", None).query_value(query.0, query.1);
        assert_eq!(executar(&f, req).status, 422);
    }

    let f = preparar("Admin");
    f.db.push_rows(vec![row(&[
        ("id", ITEM.into()),
        ("missionario_nome", "Missionário Exemplo".into()),
        ("campo_missionario", "Campo Exemplo".into()),
        ("valor_mensal_centavos", int(180_000)),
        ("ativo", int(1)),
    ])]);
    let res = enviar(&f, "Admin", Method::Get, "/compromissos", None);
    assert_eq!(res.body_json()["items"][0]["ativo"], true);

    let f = preparar("Admin");
    f.db.push_rows(vec![row(&[
        ("id", ITEM.into()),
        ("classe", "Adultos".into()),
        ("data_aula", "2026-12-13".into()),
        ("valor_centavos", int(3500)),
    ])]);
    let res = enviar(&f, "Admin", Method::Get, "/ofertas-ebd", None);
    assert_eq!(res.body_json()["items"][0]["valor_centavos"], 3500);

    // Coluna inesperada vira erro interno, nunca dado parcial.
    for path in ["/fundos", "/compromissos", "/ofertas-ebd", "/fechamentos"] {
        let f = preparar("Admin");
        f.db.push_rows(vec![row(&[("x", DbValue::Null)])]);
        assert_eq!(enviar(&f, "Admin", Method::Get, path, None).status, 500);
    }
}

#[test]
fn compromissos_criar_e_atualizar() {
    let corpo = json!({ "missionario_nome": "Missionário Exemplo", "campo_missionario": "Campo",
                        "valor_mensal_centavos": 120000 });
    let f = preparar("Tesouraria");
    let res = enviar(
        &f,
        "Tesouraria",
        Method::Post,
        "/compromissos",
        Some(corpo.clone()),
    );
    assert_eq!(res.status, 201);

    let path = format!("/compromissos/{ITEM}");
    let f = preparar("Admin");
    f.db.push(vec![affected(1)]);
    let res = enviar(&f, "Admin", Method::Put, &path, Some(corpo.clone()));
    assert_eq!(res.status, 204);
    let f = preparar("Admin");
    let res = enviar(&f, "Admin", Method::Put, &path, Some(corpo));
    assert_eq!(res.status, 404);
}

#[test]
fn confirmacao_da_oferta() {
    let path = format!("/ofertas-ebd/{ITEM}/confirmacao");
    let confirmar = |respostas: Vec<QueryResult>| {
        let f = preparar("Tesouraria");
        f.db.push(respostas);
        enviar(
            &f,
            "Tesouraria",
            Method::Post,
            &path,
            Some(json!({ "valor_centavos": 3500 })),
        )
    };
    let status = |s: &str| {
        vec![
            affected(0),
            affected(0),
            rows(vec![row(&[("status", s.into())])]),
        ]
    };
    assert_eq!(confirmar(vec![affected(1), affected(1)]).status, 201);
    assert_eq!(confirmar(vec![]).status, 404);
    assert_eq!(
        codigo(&confirmar(status("CONFIRMADA"))),
        "ERR_OFERTA_JA_CONFIRMADA"
    );
    assert_eq!(
        codigo(&confirmar(status("PENDENTE"))),
        "ERR_OFERTA_ALTERADA"
    );
}

#[test]
fn fechamento_uma_unica_vez_e_nunca_futuro() {
    let fechar = |competencia: &str, gravou: u64| {
        let f = preparar("Tesouraria");
        f.db.push(vec![affected(gravou)]);
        enviar(
            &f,
            "Tesouraria",
            Method::Post,
            "/fechamentos",
            Some(json!({ "competencia": competencia })),
        )
    };
    assert_eq!(fechar("2026-11", 1).status, 201);
    assert_eq!(codigo(&fechar("2026-11", 0)), "ERR_COMPETENCIA_JA_FECHADA");
    assert_eq!(campo(&fechar("2027-01", 1)), "ERR_COMPETENCIA_FUTURA");
    assert_eq!(campo(&fechar("", 1)), "ERR_COMPETENCIA_INVALIDA");

    let f = preparar("Secretaria");
    f.db.push_rows(vec![linha_fechamento()]);
    let res = enviar(&f, "Secretaria", Method::Get, "/fechamentos", None);
    assert_eq!(res.body_json()["items"][0]["competencia"], "2026-11");
}

fn linha_fechamento() -> Row {
    row(&[
        ("competencia", "2026-11".into()),
        ("total_entradas_centavos", int(1000)),
        ("total_saidas_centavos", int(200)),
        ("repasse_missoes_total_centavos", int(300_000)),
        ("complemento_caixa_missoes_centavos", int(50_000)),
        ("fechado_por_nome", "Exemplo".into()),
        ("fechado_em", AGORA.into()),
    ])
}

fn linha_saldo(codigo: &str, missoes: i64, valores: [i64; 5]) -> Row {
    let [anterior, entradas, saidas, estornos, arrecadado] = valores;
    row(&[
        ("fundo_id", FUNDO.into()),
        ("codigo", codigo.into()),
        ("nome", codigo.into()),
        ("compoe_base_missoes", int(missoes)),
        ("anterior", int(anterior)),
        ("entradas", int(entradas)),
        ("saidas", int(saidas)),
        ("estornos", int(estornos)),
        ("missoes", int(arrecadado)),
    ])
}

fn categoria(tipo: &str, valor: i64) -> Row {
    row(&[
        ("tipo", tipo.into()),
        ("categoria", "DIZIMO".into()),
        ("total", int(valor)),
    ])
}

#[test]
fn balancete_consolida_fundos_missoes_e_fechamento() {
    let consultar = |fechamento: Vec<Row>, competencia: &str| {
        let f = preparar("Secretaria");
        f.db.push(vec![
            rows(vec![
                linha_saldo("GERAL", 0, [1000, 500, 200, -50, 500]),
                linha_saldo("MISSOES", 1, [0, 250_000, 0, 0, 250_000]),
            ]),
            rows(vec![categoria("ENTRADA", 250_450), categoria("SAIDA", 200)]),
            rows(vec![row(&[("total", int(400_000))])]),
            rows(fechamento),
        ]);
        let req = requisicao("Secretaria", Method::Get, "/balancete", None)
            .query_value("competencia", competencia);
        executar(&f, req).body_json()
    };
    let aberto = consultar(vec![], "");
    assert_eq!(aberto["competencia"], "2026-12");
    assert_eq!(aberto["fundos"][0]["saldo_final_centavos"], 1250);
    assert_eq!(aberto["saldo_anterior_centavos"], 1000);
    assert_eq!(aberto["saldo_final_centavos"], 251_250);
    assert_eq!(
        (&aberto["entradas_centavos"], &aberto["saidas_centavos"]),
        (&json!(250_450), &json!(200))
    );
    assert_eq!(
        aberto["missoes"]["complemento_caixa_geral_centavos"],
        150_000
    );
    assert_eq!(aberto["fechamento"], Value::Null);

    // Mês fechado usa os compromissos gravados no fechamento.
    let fechado = consultar(vec![linha_fechamento()], "2026-11");
    assert_eq!(fechado["missoes"]["total_compromissos_centavos"], 300_000);
    assert_eq!(
        fechado["missoes"]["complemento_caixa_geral_centavos"],
        50_000
    );
    assert_eq!(fechado["fechamento"]["fechado_por_nome"], "Exemplo");

    let f = preparar("Admin");
    let vazio = enviar(&f, "Admin", Method::Get, "/balancete", None).body_json();
    assert_eq!(vazio["saldo_final_centavos"], 0);
    assert_eq!(vazio["missoes"]["total_compromissos_centavos"], 0);
    assert_eq!(f.db.calls.borrow().len(), 2);
}

#[test]
fn rotina_remove_somente_orfaos_antigos() {
    let f = fakes();
    assert_eq!(block_on(rotina_diaria(&f.state)).expect("vazio"), 0);
    assert!(f.db.calls.borrow().is_empty());

    let prefixo = format!("comprovantes/{IGREJA}/");
    for nome in ["orfao.pdf", "usado.pdf"] {
        let key = format!("{prefixo}{nome}");
        block_on(f.storage.put(&key, "application/pdf", vec![1])).expect("put");
    }
    assert_eq!(block_on(rotina_diaria(&f.state)).expect("recentes"), 0);

    f.clock.advance(Duration::hours(25));
    f.db.push_rows(vec![row(&[(
        "comprovante_key",
        format!("{prefixo}usado.pdf").into(),
    )])]);
    assert_eq!(block_on(rotina_diaria(&f.state)).expect("orfao"), 1);
    let restantes: Vec<_> = f.storage.objetos.borrow().keys().cloned().collect();
    assert_eq!(restantes, [format!("{prefixo}usado.pdf")]);

    f.storage.indisponivel.set(true);
    assert!(block_on(rotina_diaria(&f.state)).is_err());
}

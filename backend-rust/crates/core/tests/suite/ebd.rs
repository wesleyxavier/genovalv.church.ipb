//! EBD: validação, escopo da turma, matrículas, chamada com LWW, oferta e pacote offline.

use chrono::Duration;
use futures_executor::block_on;
use genova_core::application::ports::{DbError, DbValue, QueryResult, Row};
use genova_core::domain::ebd::{
    Campo, Chamada, ChamadaEntrada, ClasseEntrada, DadosChamada, DadosClasse, MAX_PRESENCAS,
    PresencaEntrada, ValorEntrada, fmt_lww, validar_data,
};
use genova_core::domain::shared::parse_utc;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{AGORA, CallKind, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const CLASSE: &str = "01930000-0000-7000-8000-000000000301";
const ALUNO: &str = "01930000-0000-7000-8000-000000000201";
const OUTRO: &str = "01930000-0000-7000-8000-000000000299";
const HOJE: &str = "2026-12-14";
const CHAVE: &str = "01930000-0000-7000-8000-00000000c001";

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

fn req(method: Method, path: &str) -> HttpRequest {
    HttpRequest::new(method, path)
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn linha_classe(id: &str) -> Row {
    row(&[
        ("id", id.into()),
        ("nome", "Adultos".into()),
        ("faixa_etaria", "18 a 60 anos".into()),
        ("professor_id", EU.into()),
        ("professor_nome", "Exemplo 4".into()),
        ("ativa", DbValue::Integer(1)),
        ("total_alunos", DbValue::Integer(1)),
    ])
}

fn linha_aluno(classe: &str, id: &str) -> Row {
    row(&[
        ("classe_id", classe.into()),
        ("membro_id", id.into()),
        ("nome", "Pessoa Exemplo".into()),
    ])
}

/// Classe visível com um aluno matriculado.
fn detalhe() -> Vec<QueryResult> {
    vec![
        rows(vec![linha_classe(CLASSE)]),
        rows(vec![linha_aluno(CLASSE, ALUNO)]),
    ]
}

fn linha_chamada(oferta: i64, status: Option<&str>) -> Row {
    row(&[
        ("id", "c1".into()),
        ("classe_id", CLASSE.into()),
        ("data_aula", HOJE.into()),
        ("visitantes_qtd", DbValue::Integer(2)),
        ("biblias_qtd", DbValue::Integer(3)),
        ("revistas_qtd", DbValue::Integer(4)),
        ("oferta_centavos", DbValue::Integer(oferta)),
        ("oferta_status", status.map(String::from).into()),
    ])
}

/// Cabeçalho, instantes por campo e presenças, com linhas órfãs e um campo desconhecido.
fn consultas_de_chamada(oferta: i64, status: Option<&str>) -> Vec<QueryResult> {
    let campo = |chamada: &str, nome: &str| {
        row(&[
            ("chamada_id", chamada.into()),
            ("campo", nome.into()),
            ("updated_at", AGORA.into()),
        ])
    };
    let presenca = |chamada: &str| {
        row(&[
            ("chamada_id", chamada.into()),
            ("membro_id", ALUNO.into()),
            ("presente", DbValue::Integer(1)),
            ("updated_at", AGORA.into()),
        ])
    };
    vec![
        rows(vec![linha_chamada(oferta, status)]),
        rows(vec![
            campo("c1", "visitantes_qtd"),
            campo("c1", "outro"),
            campo("zz", "biblias_qtd"),
        ]),
        rows(vec![presenca("c1"), presenca("zz")]),
    ]
}

/// Resposta da transação de gravação: `escritas` resultados vazios e as três consultas.
fn gravacao(escritas: usize, oferta: i64, status: Option<&str>) -> Vec<QueryResult> {
    let mut results = vec![QueryResult::default(); escritas];
    results.extend(consultas_de_chamada(oferta, status));
    results
}

fn corpo_chamada(membro: &str, oferta: Option<i64>) -> Value {
    let mut corpo = json!({
        "presencas": [{ "membro_id": membro, "presente": true, "updated_at": "2026-12-14T11:00:00.500Z" }],
    });
    if let Some(valor) = oferta {
        corpo["oferta_centavos"] = json!({ "valor": valor, "updated_at": "2099-01-01T00:00:00Z" });
    }
    corpo
}

fn put_chamada(data: &str, corpo: &Value) -> HttpRequest {
    req(
        Method::Put,
        &format!("/api/ebd/classes/{CLASSE}/chamadas/{data}"),
    )
    .header_value("idempotency-key", CHAVE)
    .json_body(corpo)
}

/// A chave é nova: o `claim` insere uma linha.
fn chave_nova(f: &Fakes) {
    f.db.push(vec![affected(0), affected(1)]);
}

#[test]
fn classe_valida_normaliza_e_acumula_erros() {
    let entrada = ClasseEntrada {
        nome: "  Jovens   e Adultos ".into(),
        faixa_etaria: Some("   ".into()),
        professor_id: EU.into(),
        ativa: None,
    };
    let dados = DadosClasse::validar(&entrada).expect("ok");
    assert_eq!(dados.nome, "Jovens e Adultos");
    assert_eq!((dados.faixa_etaria, dados.ativa), (None, true));

    let ruim = ClasseEntrada {
        nome: "a".into(),
        faixa_etaria: Some("x".repeat(41)),
        professor_id: "nao-uuid".into(),
        ativa: Some(false),
    };
    let erro = DadosClasse::validar(&ruim).expect_err("422");
    let campos: Vec<&str> = erro.fields.iter().map(|c| c.field.as_str()).collect();
    assert_eq!(campos, ["nome", "faixa_etaria", "professor_id"]);
    let so_nome = ClasseEntrada {
        nome: "a".into(),
        ..entrada
    };
    assert_eq!(DadosClasse::validar(&so_nome).expect_err("422").status, 422);
}

#[test]
fn chamada_valida_limita_o_futuro_e_recusa_valores_invalidos() {
    let agora = parse_utc(AGORA).expect("data");
    let valor = |valor, updated_at: &str| {
        Some(ValorEntrada {
            valor,
            updated_at: updated_at.into(),
        })
    };
    let presenca = |membro_id: &str, updated_at: &str| PresencaEntrada {
        membro_id: membro_id.into(),
        presente: true,
        updated_at: updated_at.into(),
    };
    let entrada = ChamadaEntrada {
        presencas: vec![presenca(ALUNO, "2099-01-01T00:00:00Z")],
        visitantes_qtd: valor(1, AGORA),
        biblias_qtd: valor(2, "2026-12-14T09:00:00.123Z"),
        revistas_qtd: valor(0, AGORA),
        oferta_centavos: valor(150, AGORA),
    };
    let dados = DadosChamada::validar(&entrada, agora).expect("ok");
    assert_eq!(dados.presencas[0].updated_at, fmt_lww(agora));
    assert_eq!(dados.campos[1].updated_at, "2026-12-14T09:00:00.123Z");
    assert_eq!(dados.campos.len(), 4);
    assert_eq!(dados.oferta(), Some(150));
    assert_eq!(
        DadosChamada::validar(&ChamadaEntrada::default(), agora)
            .expect("vazia")
            .oferta(),
        None
    );

    let ruim = ChamadaEntrada {
        presencas: vec![
            presenca(ALUNO, AGORA),
            presenca(ALUNO, AGORA),
            presenca("x", AGORA),
            presenca(OUTRO, "ontem"),
        ],
        visitantes_qtd: valor(-1, AGORA),
        biblias_qtd: valor(10_001, AGORA),
        revistas_qtd: valor(1, "ontem"),
        oferta_centavos: valor(-5, AGORA),
    };
    let erro = DadosChamada::validar(&ruim, agora).expect_err("422");
    assert_eq!(erro.fields.len(), 7);

    let demais = ChamadaEntrada {
        presencas: vec![presenca(ALUNO, AGORA); MAX_PRESENCAS + 1],
        ..ChamadaEntrada::default()
    };
    assert_eq!(
        DadosChamada::validar(&demais, agora)
            .expect_err("413")
            .status,
        413
    );

    assert!(validar_data(HOJE, agora).is_ok());
    assert_eq!(
        validar_data("2026-13-01", agora).expect_err("422").code,
        "ERR_DATA_AULA_INVALIDA"
    );
    // 02:00Z ainda é o dia anterior em São Paulo.
    let madrugada = agora - Duration::hours(10);
    assert_eq!(
        validar_data(HOJE, madrugada).expect_err("422").code,
        "ERR_DATA_AULA_FUTURA"
    );

    let mut chamada = Chamada::vazia(uuid::Uuid::nil(), HOJE);
    for (i, campo) in Campo::ALL.into_iter().enumerate() {
        chamada.marcado(campo).valor = i as i64;
    }
    assert_eq!(chamada.oferta_centavos.valor, 3);
}

#[test]
fn listar_filtra_pela_turma_do_professor() {
    let f = preparar("ProfessorEBD");
    f.db.push_rows(vec![linha_classe(CLASSE)]);
    let res = enviar(&f, "ProfessorEBD", req(Method::Get, "/api/ebd/classes"));
    assert_eq!(res.status, 200);
    assert_eq!(res.body_json()["items"][0]["nome"], "Adultos");
    let consulta = f.db.calls.borrow()[1].stmts[0].clone();
    assert!(consulta.sql.contains("c.ativa = 1"));
    assert_eq!(consulta.args[1], DbValue::from(EU));

    let admin = preparar("Admin");
    admin.db.push_rows(vec![]);
    let res = enviar(&admin, "Admin", req(Method::Get, "/api/ebd/classes"));
    assert_eq!(res.body_json()["items"], json!([]));
    let consulta = admin.db.calls.borrow()[1].stmts[0].clone();
    assert!(!consulta.sql.contains("AND c.ativa = 1"));
    assert_eq!(consulta.args[1], DbValue::Null);

    let membro = preparar("Membro");
    let res = enviar(&membro, "Membro", req(Method::Get, "/api/ebd/classes"));
    assert_eq!(res.status, 403);
}

#[test]
fn detalhar_traz_alunos_e_turma_alheia_nao_existe() {
    let f = preparar("ProfessorEBD");
    f.db.push(detalhe());
    let path = format!("/api/ebd/classes/{CLASSE}");
    let res = enviar(&f, "ProfessorEBD", req(Method::Get, &path));
    assert_eq!(res.body_json()["alunos"][0]["membro_id"], ALUNO);

    let f = preparar("ProfessorEBD");
    let res = enviar(&f, "ProfessorEBD", req(Method::Get, &path));
    assert_eq!(res.status, 404);

    let f = preparar("Admin");
    let res = enviar(&f, "Admin", req(Method::Get, "/api/ebd/classes/abc"));
    assert_eq!(res.status, 404);
}

#[test]
fn criar_e_atualizar_classe() {
    let corpo = json!({ "nome": "Adultos", "professor_id": EU });
    let post = || req(Method::Post, "/api/ebd/classes").json_body(&corpo);

    let f = preparar("Secretaria");
    f.db.push(vec![affected(1)]);
    let res = enviar(&f, "Secretaria", post());
    assert_eq!(res.status, 201, "{:?}", res.body_json());

    let f = preparar("Secretaria");
    f.db.push(vec![affected(0)]);
    let res = enviar(&f, "Secretaria", post());
    assert_eq!(
        res.body_json()["fields"][0]["code"],
        "ERR_PROFESSOR_INVALIDO"
    );

    let f = preparar("ProfessorEBD");
    assert_eq!(enviar(&f, "ProfessorEBD", post()).status, 403);

    let put = || req(Method::Put, &format!("/api/ebd/classes/{CLASSE}")).json_body(&corpo);
    let existe = || rows(vec![row(&[("id", CLASSE.into())])]);
    let f = preparar("Admin");
    f.db.push(vec![existe()]);
    f.db.push(vec![affected(1)]);
    assert_eq!(enviar(&f, "Admin", put()).status, 204);

    let f = preparar("Admin");
    f.db.push(vec![existe()]);
    f.db.push(vec![affected(0)]);
    assert_eq!(enviar(&f, "Admin", put()).status, 422);

    let f = preparar("Admin");
    assert_eq!(enviar(&f, "Admin", put()).status, 404);
}

#[test]
fn matricular_e_desmatricular() {
    let path = format!("/api/ebd/classes/{CLASSE}/matriculas/{ALUNO}");
    let existe = || rows(vec![row(&[("id", CLASSE.into())])]);
    let matriculado = || rows(vec![row(&[("membro_id", ALUNO.into())])]);

    let f = preparar("Admin");
    f.db.push(vec![existe()]);
    f.db.push(vec![affected(1), matriculado()]);
    assert_eq!(enviar(&f, "Admin", req(Method::Put, &path)).status, 204);
    assert_eq!(f.db.calls.borrow()[2].kind, CallKind::Transaction);

    let f = preparar("Admin");
    f.db.push(vec![existe()]);
    let res = enviar(&f, "Admin", req(Method::Put, &path));
    assert_eq!(codigo(&res), "ERR_ALUNO_INVALIDO");

    for method in [Method::Put, Method::Delete] {
        let f = preparar("Admin");
        assert_eq!(enviar(&f, "Admin", req(method, &path)).status, 404);
    }

    let f = preparar("Secretaria");
    f.db.push(vec![existe()]);
    assert_eq!(
        enviar(&f, "Secretaria", req(Method::Delete, &path)).status,
        204
    );
}

#[test]
fn consultar_chamada_vazia_ou_registrada() {
    let path = format!("/api/ebd/classes/{CLASSE}/chamadas/{HOJE}");

    let f = preparar("ProfessorEBD");
    f.db.push(detalhe());
    let res = enviar(&f, "ProfessorEBD", req(Method::Get, &path));
    let corpo = res.body_json();
    assert_eq!(corpo["registrada"], false);
    assert_eq!(corpo["classe"]["nome"], "Adultos");
    assert_eq!(corpo["alunos"][0]["membro_id"], ALUNO);

    let f = preparar("Admin");
    f.db.push(detalhe());
    f.db.push(consultas_de_chamada(500, Some("PENDENTE")));
    let corpo = enviar(&f, "Admin", req(Method::Get, &path)).body_json();
    assert_eq!(corpo["registrada"], true);
    assert_eq!(
        corpo["visitantes_qtd"],
        json!({ "valor": 2, "updated_at": AGORA })
    );
    assert_eq!(corpo["biblias_qtd"]["updated_at"], Value::Null);
    assert_eq!(corpo["presencas"].as_array().map(Vec::len), Some(1));
    assert_eq!(corpo["oferta_status"], "PENDENTE");

    let f = preparar("Admin");
    let futura = format!("/api/ebd/classes/{CLASSE}/chamadas/2027-01-01");
    let res = enviar(&f, "Admin", req(Method::Get, &futura));
    assert_eq!(codigo(&res), "ERR_DATA_AULA_FUTURA");
}

#[test]
fn historico_paginado_da_classe() {
    let path = format!("/api/ebd/classes/{CLASSE}/chamadas");
    let linha = row(&[
        ("data_aula", HOJE.into()),
        ("presentes", DbValue::Integer(3)),
        ("total", DbValue::Integer(4)),
        ("visitantes_qtd", DbValue::Integer(1)),
        ("biblias_qtd", DbValue::Integer(2)),
        ("revistas_qtd", DbValue::Integer(2)),
        ("oferta_centavos", DbValue::Integer(100)),
    ]);
    let f = preparar("Admin");
    f.db.push(detalhe());
    f.db.push(vec![
        rows(vec![row(&[("total", DbValue::Integer(9))])]),
        rows(vec![linha]),
    ]);
    let corpo = enviar(&f, "Admin", req(Method::Get, &path)).body_json();
    assert_eq!(corpo["total"], 9);
    assert_eq!(corpo["items"][0]["presentes"], 3);

    let f = preparar("Admin");
    f.db.push(detalhe());
    let corpo = enviar(&f, "Admin", req(Method::Get, &path)).body_json();
    assert_eq!(corpo["total"], 0);
}

#[test]
fn registrar_chamada_grava_em_uma_transacao() {
    let f = preparar("ProfessorEBD");
    chave_nova(&f);
    f.db.push(detalhe());
    // Cabeçalho, presença, visitantes e oferta (valor e instante) e três fechamentos.
    f.db.push(gravacao(9, 250, Some("PENDENTE")));
    let mut corpo = corpo_chamada(ALUNO, Some(250));
    corpo["visitantes_qtd"] = json!({ "valor": 2, "updated_at": AGORA });
    let res = enviar(&f, "ProfessorEBD", put_chamada(HOJE, &corpo));
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    assert_eq!(res.body_json()["warnings"], json!([]));
    assert_eq!(res.body_json()["chamada"]["oferta_centavos"]["valor"], 250);

    let calls = f.db.calls.borrow();
    let transacao = &calls[3];
    assert_eq!(transacao.kind, CallKind::Transaction);
    assert_eq!(transacao.stmts.len(), 12);
    assert!(
        transacao.stmts[1]
            .sql
            .contains("excluded.updated_at > ebd_presencas.updated_at")
    );
    assert!(transacao.stmts[4].sql.contains("CONFIRMADA"));
    assert!(transacao.stmts[7].sql.contains("ofertas_ebd_pendentes"));
}

#[test]
fn oferta_confirmada_gera_aviso_somente_quando_o_valor_difere() {
    for (enviada, avisos) in [
        (Some(900), json!(["WARN_OFERTA_JA_CONFIRMADA"])),
        (Some(250), json!([])),
        (None, json!([])),
    ] {
        let f = preparar("Admin");
        chave_nova(&f);
        f.db.push(detalhe());
        let escritas = if enviada.is_some() { 7 } else { 5 };
        f.db.push(gravacao(escritas, 250, Some("CONFIRMADA")));
        let res = enviar(
            &f,
            "Admin",
            put_chamada(HOJE, &corpo_chamada(ALUNO, enviada)),
        );
        assert_eq!(res.body_json()["warnings"], avisos);
    }
}

#[test]
fn chamada_sem_chave_turma_alheia_ou_aluno_de_fora_nao_grava() {
    let corpo = corpo_chamada(ALUNO, None);
    let path = format!("/api/ebd/classes/{CLASSE}/chamadas/{HOJE}");

    let f = preparar("Admin");
    let sem_chave = req(Method::Put, &path).json_body(&corpo);
    assert_eq!(
        codigo(&enviar(&f, "Admin", sem_chave)),
        "ERR_IDEMPOTENCY_KEY_INVALIDA"
    );

    let f = preparar("ProfessorEBD");
    chave_nova(&f);
    let res = enviar(&f, "ProfessorEBD", put_chamada(HOJE, &corpo));
    assert_eq!(res.status, 404);

    let f = preparar("Admin");
    chave_nova(&f);
    f.db.push(detalhe());
    let res = enviar(&f, "Admin", put_chamada(HOJE, &corpo_chamada(OUTRO, None)));
    assert_eq!(codigo(&res), "ERR_ALUNO_NAO_MATRICULADO");
    assert!(f.db.sql().iter().all(|s| !s.contains("INTO ebd_chamadas")));

    // Sem o cabeçalho de volta, a gravação é tratada como falha interna.
    let f = preparar("Admin");
    chave_nova(&f);
    f.db.push(detalhe());
    assert_eq!(enviar(&f, "Admin", put_chamada(HOJE, &corpo)).status, 500);

    let f = preparar("Admin");
    chave_nova(&f);
    f.db.push(detalhe());
    f.db.push_err(DbError::Unavailable);
    assert_eq!(enviar(&f, "Admin", put_chamada(HOJE, &corpo)).status, 503);
}

#[test]
fn pacote_offline_agrupa_alunos_por_classe() {
    const OUTRA: &str = "01930000-0000-7000-8000-000000000302";
    let f = preparar("Admin");
    f.db.push_rows(vec![linha_classe(CLASSE), linha_classe(OUTRA)]);
    f.db.push_rows(vec![linha_aluno(OUTRA, OUTRO), linha_aluno(CLASSE, ALUNO)]);
    f.db.push(consultas_de_chamada(0, None));
    let res = enviar(&f, "Admin", req(Method::Get, "/api/ebd/offline-pacote"));
    let corpo = res.body_json();
    assert_eq!(corpo["hoje"], HOJE);
    assert_eq!(corpo["classes"][0]["alunos"][0]["membro_id"], ALUNO);
    assert_eq!(corpo["classes"][1]["alunos"][0]["membro_id"], OUTRO);
    assert_eq!(corpo["chamadas"][0]["data_aula"], HOJE);
    assert_eq!(
        f.db.calls.borrow()[3].stmts[0].args.last(),
        Some(&DbValue::from("2026-11-09"))
    );

    let f = preparar("Tesouraria");
    let res = enviar(
        &f,
        "Tesouraria",
        req(Method::Get, "/api/ebd/offline-pacote"),
    );
    assert_eq!(res.status, 403);
}

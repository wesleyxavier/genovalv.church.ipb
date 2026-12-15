//! Membros e LGPD: validação, escopo, máscara, auditoria, proteções e retenção.

use chrono::Duration;
use futures_executor::block_on;
use genova_core::application::membros::rotina_diaria;
use genova_core::application::ports::{DbError, DbValue, QueryResult, Row};
use genova_core::domain::membros::{DadosMembro, MembroEntrada, TermoConsentimento, Vinculo};
use genova_core::domain::rbac::Perfil;
use genova_core::domain::shared::parse_utc;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{AGORA, CallKind, Fakes, affected, fakes, row, rows};
use serde_json::{Value, json};

const EU: &str = "01930000-0000-7000-8000-000000000002";
const OUTRO: &str = "01930000-0000-7000-8000-000000000099";
const CPF: &str = "52998224725";

fn usuario(perfil: &str) -> Row {
    row(&[
        ("perfil", perfil.into()),
        ("nome_exibicao", "Exemplo".into()),
        ("email", DbValue::Null),
    ])
}

fn basico(id: &str, cpf: Option<&str>) -> Row {
    let opt = |v: Option<&str>| DbValue::from(v.map(String::from));
    row(&[
        ("id", id.into()),
        ("nome_completo", "Pessoa Exemplo".into()),
        ("nome_exibicao", "Exemplo".into()),
        ("perfil", "Membro".into()),
        ("vinculo", "MEMBRO".into()),
        ("ativo", DbValue::Integer(1)),
        ("cpf", opt(cpf)),
        ("telefone", opt(Some("11900000000"))),
        ("email", opt(Some("pessoa@example.com"))),
        ("data_batismo", DbValue::Null),
        ("consentimento_lgpd_versao", "1.0".into()),
        ("consentimento_lgpd_em", AGORA.into()),
        ("retencao_ate", DbValue::Null),
        ("anonimizado_em", DbValue::Null),
        ("created_at", AGORA.into()),
        ("data_nascimento", DbValue::Null),
        ("familia_id", DbValue::Null),
        ("familia", opt(Some("Família Exemplo"))),
    ])
}

fn situacao(perfil: &str, ativo: bool, anonimizado: bool) -> Row {
    row(&[
        ("perfil", perfil.into()),
        ("vinculo", "VISITANTE".into()),
        ("ativo", DbValue::Integer(i64::from(ativo))),
        (
            "anonimizado_em",
            anonimizado.then(|| AGORA.to_string()).into(),
        ),
    ])
}

fn nome(valor: &str) -> QueryResult {
    rows(vec![row(&[("nome", valor.into())])])
}

/// Enfileira a resposta do guard e envia a requisição com o perfil informado.
fn enviar_como(f: &Fakes, perfil: &str, req: HttpRequest) -> HttpResponse {
    let req = req
        .header_value("x-dev-user-id", EU)
        .header_value("x-dev-profile", perfil);
    block_on(App::new(f.state.clone()).handle(req))
}

/// Fakes com o guard já roteirizado; as respostas do caso de uso vêm depois.
fn preparar(perfil: &str) -> Fakes {
    let f = fakes();
    f.db.push_rows(vec![usuario(perfil)]);
    f
}

fn get(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Get, path)
}

fn post(path: &str) -> HttpRequest {
    HttpRequest::new(Method::Post, path)
}

fn ficha(id: &str) -> HttpRequest {
    get(&format!("/api/membros/{id}"))
}

fn acao(id: &str, sufixo: &str) -> HttpRequest {
    post(&format!("/api/membros/{id}/{sufixo}"))
}

fn cadastro(extra: Value) -> Value {
    let mut base = json!({
        "nome_completo": "Pessoa  Exemplo ",
        "nome_exibicao": "Exemplo",
        "consentimento_lgpd_versao": "1.0"
    });
    for (chave, valor) in extra.as_object().cloned().unwrap_or_default() {
        base[chave] = valor;
    }
    base
}

fn criar(corpo: &Value) -> HttpRequest {
    post("/api/membros").json_body(corpo)
}

fn atualizar(id: &str, corpo: &Value) -> HttpRequest {
    HttpRequest::new(Method::Put, &format!("/api/membros/{id}")).json_body(corpo)
}

fn codigo(res: &HttpResponse) -> String {
    res.body_json()["code"].as_str().unwrap_or_default().into()
}

fn sql_do(f: &Fakes, chamada: usize) -> Vec<String> {
    f.db.calls.borrow()[chamada]
        .stmts
        .iter()
        .map(|s| s.sql.clone())
        .collect()
}

#[test]
fn validacao_normaliza_e_acumula_erros_por_campo() {
    let agora = parse_utc(AGORA).expect("data");
    let entrada = MembroEntrada {
        nome_completo: "  Pessoa   Exemplo ".into(),
        nome_exibicao: "Exemplo".into(),
        cpf: Some("529.982.247-25".into()),
        telefone: Some("(11) 90000-0000".into()),
        email: Some("Pessoa@Example.com".into()),
        data_batismo: Some("2020-01-01".into()),
        data_nascimento: Some("1990-02-03".into()),
        perfil: Some("Secretaria".into()),
        vinculo: Some("CONGREGADO".into()),
    };
    let dados = DadosMembro::validar(&entrada, Perfil::Membro, Vinculo::Membro, agora).expect("ok");
    assert_eq!(dados.nome_completo, "Pessoa Exemplo");
    assert_eq!(dados.cpf.as_deref(), Some(CPF));
    assert_eq!(dados.telefone.as_deref(), Some("11900000000"));
    assert_eq!(dados.email.as_deref(), Some("pessoa@example.com"));
    assert_eq!(dados.perfil, Perfil::Secretaria);
    assert_eq!(dados.vinculo, Vinculo::Congregado);

    let vazia = MembroEntrada {
        nome_completo: "Pessoa".into(),
        nome_exibicao: "Pe".into(),
        cpf: Some(" ".into()),
        ..MembroEntrada::default()
    };
    let dados = DadosMembro::validar(&vazia, Perfil::Admin, Vinculo::Visitante, agora).expect("ok");
    assert_eq!(
        (dados.cpf, dados.perfil, dados.vinculo),
        (None, Perfil::Admin, Vinculo::Visitante)
    );

    let ruim = MembroEntrada {
        nome_completo: "a".into(),
        nome_exibicao: "b".into(),
        cpf: Some("11111111111".into()),
        telefone: Some("11x".into()),
        email: Some("sem-arroba".into()),
        data_batismo: Some("2999-01-01".into()),
        data_nascimento: Some("1800-01-01".into()),
        perfil: Some("Root".into()),
        vinculo: Some("OUTRO".into()),
    };
    let erro =
        DadosMembro::validar(&ruim, Perfil::Membro, Vinculo::Membro, agora).expect_err("422");
    let campos: Vec<&str> = erro.fields.iter().map(|c| c.field.as_str()).collect();
    assert_eq!(
        campos,
        [
            "nome_completo",
            "nome_exibicao",
            "cpf",
            "email",
            "telefone",
            "data_batismo",
            "data_nascimento",
            "perfil",
            "vinculo"
        ]
    );
    let data = MembroEntrada {
        data_batismo: Some("ontem".into()),
        ..vazia
    };
    assert!(DadosMembro::validar(&data, Perfil::Membro, Vinculo::Membro, agora).is_err());
}

#[test]
fn retencao_por_vinculo_e_termo() {
    let agora = parse_utc(AGORA).expect("data");
    let em = |dias| genova_core::domain::shared::fmt_utc(agora + Duration::days(dias));
    assert_eq!(Vinculo::Membro.retencao_ate(agora), em(730));
    assert_eq!(Vinculo::Congregado.retencao_ate(agora), em(730));
    assert_eq!(Vinculo::Visitante.retencao_ate(agora), em(180));
    assert_eq!(
        TermoConsentimento::aceitar(Some("1.0"), agora)
            .expect("termo")
            .em,
        AGORA
    );
    for versao in [None, Some("0.9")] {
        assert!(TermoConsentimento::aceitar(versao, agora).is_err());
    }
}

#[test]
fn cadastro_grava_consentimento_e_nao_devolve_pii() {
    let f = preparar("Secretaria");
    let res = enviar_como(&f, "Secretaria", criar(&cadastro(json!({ "cpf": CPF }))));
    assert_eq!(res.status, 201);
    assert_eq!(res.body_json().as_object().expect("objeto").len(), 1);
    let calls = f.db.calls.borrow();
    let args = &calls[1].stmts[0].args;
    assert_eq!(args[2], DbValue::from("Pessoa Exemplo"));
    assert!(args.contains(&DbValue::from(AGORA)));
}

#[test]
fn cadastro_recusas() {
    let casos = [
        (
            "Secretaria",
            cadastro(json!({ "consentimento_lgpd_versao": null })),
            422,
            "ERR_CONSENTIMENTO_OBRIGATORIO",
        ),
        (
            "Secretaria",
            cadastro(json!({ "email": "x" })),
            422,
            "ERR_VALIDACAO",
        ),
        (
            "Secretaria",
            cadastro(json!({ "perfil": "Tesouraria" })),
            403,
            "ERR_ACESSO_NEGADO",
        ),
        ("Membro", cadastro(json!({})), 403, "ERR_ACESSO_NEGADO"),
    ];
    for (perfil, corpo, status, esperado) in casos {
        let f = preparar(perfil);
        let res = enviar_como(&f, perfil, criar(&corpo));
        assert_eq!((res.status, codigo(&res).as_str()), (status, esperado));
        assert_eq!(f.db.calls.borrow().len(), 1, "nada gravado");
    }

    let f = preparar("Admin");
    let res = enviar_como(&f, "Admin", post("/api/membros"));
    assert_eq!(res.status, 400);
}

#[test]
fn cadastro_cpf_duplicado_e_falha_de_banco() {
    for (erro, status, esperado) in [
        (
            DbError::Unique("membros.cpf".into()),
            409,
            "ERR_CPF_DUPLICADO",
        ),
        (DbError::Unavailable, 503, "ERR_BANCO_INDISPONIVEL"),
    ] {
        let f = preparar("Admin");
        f.db.push_err(erro);
        let res = enviar_como(
            &f,
            "Admin",
            criar(&cadastro(json!({ "perfil": "Secretaria" }))),
        );
        assert_eq!((res.status, codigo(&res).as_str()), (status, esperado));
    }
}

#[test]
fn atualizacao_respeita_perfil_protegido() {
    let corpo = |perfil: &str| cadastro(json!({ "perfil": perfil }));
    // Secretaria: não edita Admin nem muda perfil.
    for (alvo, novo) in [("Admin", "Admin"), ("Membro", "Admin")] {
        let f = preparar("Secretaria");
        f.db.push_rows(vec![situacao(alvo, true, false)]);
        let res = enviar_como(&f, "Secretaria", atualizar(OUTRO, &corpo(novo)));
        assert_eq!(res.status, 403);
        assert_eq!(f.db.calls.borrow().len(), 2);
    }

    // Manter o perfil é permitido.
    let f = preparar("Secretaria");
    f.db.push_rows(vec![situacao("ProfessorEBD", true, false)]);
    f.db.push(vec![affected(1)]);
    let res = enviar_como(&f, "Secretaria", atualizar(OUTRO, &corpo("ProfessorEBD")));
    assert_eq!(res.status, 204);
    assert!(sql_do(&f, 2)[0].contains("anonimizado_em IS NULL"));

    // Último Admin não é rebaixado.
    let f = preparar("Admin");
    f.db.push_rows(vec![situacao("Admin", true, false)]);
    f.db.push(vec![affected(0)]);
    let res = enviar_como(&f, "Admin", atualizar(EU, &corpo("Membro")));
    assert_eq!(codigo(&res), "ERR_OPERACAO_PROTEGIDA");

    for (linhas, status) in [(vec![], 404), (vec![situacao("Membro", false, true)], 409)] {
        let f = preparar("Admin");
        f.db.push_rows(linhas);
        let res = enviar_como(&f, "Admin", atualizar(OUTRO, &corpo("Membro")));
        assert_eq!(res.status, status);
    }

    let f = preparar("Admin");
    let res = enviar_como(&f, "Admin", atualizar("nao-e-uuid", &corpo("Membro")));
    assert_eq!(res.status, 404);

    let f = preparar("Admin");
    f.db.push_rows(vec![situacao("Membro", true, false)]);
    f.db.push_err(DbError::Unique("membros.cpf".into()));
    let res = enviar_como(&f, "Admin", atualizar(OUTRO, &corpo("Membro")));
    assert_eq!(codigo(&res), "ERR_CPF_DUPLICADO");
}

fn pagina(f: &Fakes, total: i64, itens: Vec<Row>) {
    f.db.push(vec![
        rows(vec![row(&[("total", DbValue::Integer(total))])]),
        rows(itens),
    ]);
}

#[test]
fn lista_global_mascara_cpf_e_trata_busca_como_texto() {
    let f = preparar("Admin");
    pagina(&f, 21, vec![basico(OUTRO, Some(CPF)), basico(EU, None)]);
    let req = get("/api/membros")
        .query_value("q", " 50%_\\' ")
        .query_value("situacao", "ativos")
        .query_value("vinculo", "MEMBRO")
        .query_value("page", "2");
    let res = enviar_como(&f, "Admin", req);
    assert_eq!(res.status, 200);
    let body = res.body_json();
    assert_eq!(
        (body["total"].as_i64(), body["page"].as_i64()),
        (Some(21), Some(2))
    );
    assert_eq!(body["items"][0]["cpf_mascarado"], "***.982.247-**");
    assert_eq!(body["items"][0]["email"], "pessoa@example.com");
    assert!(body["items"][0].get("cpf").is_none());
    assert!(body["items"][0].get("telefone").is_none());
    assert!(body["items"][1].get("cpf_mascarado").is_none());

    let sql = sql_do(&f, 1);
    assert!(sql[1].contains("email LIKE ? ESCAPE"));
    assert!(!sql.join(" ").contains("auditoria"));
    assert!(
        f.db.calls.borrow()[1].stmts[0]
            .args
            .contains(&DbValue::from("%50\\%\\_\\\\'%"))
    );
}

#[test]
fn lista_restrita_filtra_escopo_e_omite_contato() {
    for (perfil, trecho) in [
        ("ProfessorEBD", "ebd_matriculas"),
        ("LiderCelula", "celula_membros"),
        ("LiderMinisterio", "ministerio_membros"),
        ("Membro", "church_id = ? AND id = ?"),
    ] {
        let f = preparar(perfil);
        pagina(&f, 1, vec![basico(OUTRO, Some(CPF))]);
        let req = get("/api/membros")
            .query_value("q", "a")
            .query_value("situacao", "inativos");
        let body = enviar_como(&f, perfil, req).body_json();
        assert!(body["items"][0].get("email").is_none(), "{perfil}");
        assert!(body["items"][0].get("cpf_mascarado").is_none(), "{perfil}");
        let sql = sql_do(&f, 1);
        assert!(sql[0].contains(trecho), "{perfil}: {}", sql[0]);
        assert!(!sql[0].contains("email"), "{perfil}");
    }
}

#[test]
fn lista_filtros_invalidos_e_resposta_vazia() {
    for (nome, valor) in [("situacao", "x"), ("vinculo", "x"), ("page", "0")] {
        let f = preparar("Admin");
        let res = enviar_como(&f, "Admin", get("/api/membros").query_value(nome, valor));
        assert_eq!(res.status, 422, "{nome}");
    }
    let f = preparar("Tesouraria");
    let req = get("/api/membros").query_value("situacao", "todos");
    let body = enviar_como(&f, "Tesouraria", req).body_json();
    assert_eq!(body["total"], 0);
}

fn ficha_completa(f: &Fakes, id: &str) {
    f.db.push(vec![
        rows(vec![basico(id, Some(CPF))]),
        affected(1),
        nome("Turma Exemplo"),
        nome("Célula Exemplo"),
        nome("Louvor"),
        nome("Pessoa Parente"),
    ]);
}

#[test]
fn ficha_sensivel_audita_na_mesma_transacao() {
    for (perfil, id) in [("Admin", OUTRO), ("Membro", EU)] {
        let f = preparar(perfil);
        ficha_completa(&f, id);
        let res = enviar_como(&f, perfil, ficha(id));
        assert_eq!(res.status, 200);
        let body = res.body_json();
        assert_eq!(body["cpf"], CPF);
        assert_eq!(body["vinculos"]["turmas"][0], "Turma Exemplo");
        assert_eq!(body["vinculos"]["celulas"][0], "Célula Exemplo");
        assert_eq!(body["vinculos"]["ministerios"][0], "Louvor");
        assert_eq!(body["vinculos"]["familiares"][0], "Pessoa Parente");
        assert_eq!(body["familia"], "Família Exemplo");
        assert_eq!(f.db.calls.borrow()[1].kind, CallKind::Transaction);
        assert!(sql_do(&f, 1)[1].contains("auditoria_acesso_dados"));
    }
}

#[test]
fn ficha_falha_de_auditoria_nao_entrega_dados() {
    let f = preparar("Admin");
    f.db.push_err(DbError::Unavailable);
    let res = enviar_como(&f, "Admin", ficha(OUTRO));
    assert_eq!(res.status, 503);
    assert!(res.body_json().get("cpf").is_none());

    let f = preparar("Admin");
    let res = enviar_como(&f, "Admin", ficha(OUTRO));
    assert_eq!(res.status, 404);
}

#[test]
fn ficha_de_terceiro_em_escopo_restrito_e_basica() {
    let f = preparar("ProfessorEBD");
    f.db.push_rows(vec![basico(OUTRO, Some(CPF))]);
    let res = enviar_como(&f, "ProfessorEBD", ficha(OUTRO));
    assert_eq!(res.status, 200);
    let body = res.body_json();
    for campo in ["cpf", "telefone", "email", "vinculos"] {
        assert!(body.get(campo).is_none(), "{campo}");
    }
    assert!(!sql_do(&f, 1).join(" ").contains("auditoria"));

    let f = preparar("Membro");
    let res = enviar_como(&f, "Membro", ficha(OUTRO));
    assert_eq!(res.status, 404);
}

#[test]
fn inativacao_calcula_retencao_e_protege() {
    let f = preparar("Admin");
    f.db.push_rows(vec![situacao("Membro", true, false)]);
    f.db.push(vec![affected(1)]);
    let res = enviar_como(&f, "Admin", acao(OUTRO, "inativacao"));
    assert_eq!(res.status, 204);
    let retencao = Vinculo::Visitante.retencao_ate(parse_utc(AGORA).expect("data"));
    assert_eq!(
        f.db.calls.borrow()[2].stmts[0].args[0],
        DbValue::from(retencao)
    );

    // Já inativo: nada muda.
    let f = preparar("Admin");
    f.db.push_rows(vec![situacao("Membro", false, false)]);
    assert_eq!(
        enviar_como(&f, "Admin", acao(OUTRO, "inativacao")).status,
        204
    );
    // Situação lida e histórico gravado; o cadastro não muda.
    assert_eq!(f.db.calls.borrow().len(), 3);

    // A si mesmo, Admin por Secretaria, último Admin.
    for (perfil, alvo, id, esperado) in [
        ("Admin", "Admin", EU, "ERR_OPERACAO_PROTEGIDA"),
        ("Secretaria", "Admin", OUTRO, "ERR_ACESSO_NEGADO"),
        ("Admin", "Admin", OUTRO, "ERR_OPERACAO_PROTEGIDA"),
    ] {
        let f = preparar(perfil);
        f.db.push_rows(vec![situacao(alvo, true, false)]);
        f.db.push(vec![affected(0)]);
        let res = enviar_como(&f, perfil, acao(id, "inativacao"));
        assert_eq!(codigo(&res), esperado);
    }
}

#[test]
fn reativacao_limpa_retencao_e_recusa_anonimizado() {
    let f = preparar("Secretaria");
    f.db.push_rows(vec![situacao("Membro", false, false)]);
    let res = enviar_como(&f, "Secretaria", acao(OUTRO, "reativacao"));
    assert_eq!(res.status, 204);
    assert!(sql_do(&f, 2)[0].contains("retencao_ate = NULL"));

    let f = preparar("Admin");
    f.db.push_rows(vec![situacao("Membro", false, true)]);
    let res = enviar_como(&f, "Admin", acao(OUTRO, "reativacao"));
    assert_eq!(codigo(&res), "ERR_MEMBRO_ANONIMIZADO");

    let f = preparar("Secretaria");
    f.db.push_rows(vec![situacao("Admin", false, false)]);
    let res = enviar_como(&f, "Secretaria", acao(OUTRO, "reativacao"));
    assert_eq!(res.status, 403);
}

#[test]
fn anonimizacao_apaga_vinculos_e_protege() {
    let f = preparar("Admin");
    f.db.push_rows(vec![situacao("Membro", true, false)]);
    f.db.push(vec![affected(1)]);
    let res = enviar_como(&f, "Admin", acao(OUTRO, "anonimizacao"));
    assert_eq!(res.status, 204);
    let sql = sql_do(&f, 2);
    assert_eq!(f.db.calls.borrow()[2].kind, CallKind::Transaction);
    assert!(sql[0].contains("'Membro Anonimizado'"));
    for tabela in [
        "sessoes",
        "convites_acesso",
        "celula_membros",
        "ministerio_lideres",
        "ministerio_membros",
        "ebd_matriculas",
    ] {
        assert!(
            sql.iter()
                .any(|s| s.starts_with(&format!("DELETE FROM {tabela}"))),
            "{tabela}"
        );
    }
    let todo = sql.join(" ");
    assert!(!todo.contains("ebd_presencas") && !todo.contains("lancamentos"));

    for (linha, id, esperado) in [
        (
            situacao("Membro", false, true),
            OUTRO,
            "ERR_MEMBRO_ANONIMIZADO",
        ),
        (
            situacao("Membro", true, false),
            EU,
            "ERR_OPERACAO_PROTEGIDA",
        ),
        (
            situacao("Admin", true, false),
            OUTRO,
            "ERR_OPERACAO_PROTEGIDA",
        ),
    ] {
        let f = preparar("Admin");
        f.db.push_rows(vec![linha]);
        f.db.push(vec![affected(0)]);
        let res = enviar_como(&f, "Admin", acao(id, "anonimizacao"));
        assert_eq!(codigo(&res), esperado);
    }
}

#[test]
fn exportacao_consolida_e_audita() {
    let f = preparar("Membro");
    let presenca = row(&[
        ("data_aula", "2026-12-06".into()),
        ("classe", "Adultos".into()),
        ("presente", DbValue::Integer(1)),
    ]);
    let contribuicao = row(&[
        ("created_at", AGORA.into()),
        ("competencia", "2026-12".into()),
        ("fundo", "Fundo Geral".into()),
        ("categoria", "DIZIMO".into()),
        ("tipo", "ENTRADA".into()),
        ("valor_centavos", DbValue::Integer(1000)),
        ("estornado", DbValue::Integer(0)),
    ]);
    f.db.push(vec![
        rows(vec![basico(EU, Some(CPF))]),
        affected(1),
        rows(vec![presenca]),
        rows(vec![contribuicao]),
        nome("Adultos"),
    ]);
    let res = enviar_como(
        &f,
        "Membro",
        get(&format!("/api/membros/{EU}/exportacao-lgpd")),
    );
    assert_eq!(res.status, 200);
    let body = res.body_json();
    assert_eq!(body["gerado_em"], AGORA);
    assert_eq!(body["cadastro"]["cpf"], CPF);
    assert_eq!(body["presencas"][0]["presente"], true);
    assert_eq!(body["contribuicoes"][0]["valor_centavos"], 1000);
    assert_eq!(body["vinculos"]["turmas"][0], "Adultos");
    assert!(sql_do(&f, 1)[1].contains("'exportacao_lgpd'"));
}

#[test]
fn exportacao_de_terceiro_ou_inexistente() {
    let f = preparar("Tesouraria");
    let res = enviar_como(
        &f,
        "Tesouraria",
        get(&format!("/api/membros/{OUTRO}/exportacao-lgpd")),
    );
    assert_eq!(res.status, 404);
    assert_eq!(f.db.calls.borrow().len(), 1);

    let f = preparar("Admin");
    let res = enviar_como(
        &f,
        "Admin",
        get(&format!("/api/membros/{OUTRO}/exportacao-lgpd")),
    );
    assert_eq!(res.status, 404);
}

#[test]
fn rotina_anonimiza_vencidos() {
    let f = fakes();
    f.db.push(vec![affected(2)]);
    assert_eq!(block_on(rotina_diaria(&f.state)), Ok(2));
    assert!(sql_do(&f, 0)[0].contains("retencao_ate < ?"));

    assert_eq!(block_on(rotina_diaria(&f.state)), Ok(0));
    f.db.push_err(DbError::Unavailable);
    assert!(block_on(rotina_diaria(&f.state)).is_err());
}

#[test]
fn data_de_nascimento_e_gravada_junto_com_o_cadastro() {
    let f = preparar("Admin");
    let corpo = cadastro(json!({ "data_nascimento": "1990-02-03" }));
    assert_eq!(enviar_como(&f, "Admin", criar(&corpo)).status, 201);
    assert_eq!(f.db.calls.borrow()[1].kind, CallKind::Transaction);
    assert!(sql_do(&f, 1)[1].contains("INSERT INTO membros_extra"));

    let f = preparar("Admin");
    f.db.push_rows(vec![situacao("Membro", true, false)]);
    f.db.push(vec![affected(1)]);
    let res = enviar_como(&f, "Admin", atualizar(OUTRO, &corpo));
    assert_eq!(res.status, 204);
    assert!(sql_do(&f, 2)[1].contains("changes() = 1"));
    assert_eq!(
        f.db.calls.borrow()[2].stmts[1].args[2],
        DbValue::from("1990-02-03")
    );
}

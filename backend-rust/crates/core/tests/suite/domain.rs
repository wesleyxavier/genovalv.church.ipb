//! Value objects, tempo e erros semânticos.

use genova_core::application::ids::UuidV7Gen;
use genova_core::application::ports::{
    DbError, DbValue, IdPort, LogEvent, LogLevel, Stmt, StorageError,
};
use genova_core::domain::shared::*;
use genova_core::testing::{row, seq_ids};

fn instante(value: &str) -> chrono::DateTime<chrono::Utc> {
    parse_utc(value).expect("instante valido")
}

#[test]
fn cpf_valida_digitos_e_mascara() {
    let cpf = Cpf::parse("529.982.247-25").expect("cpf");
    assert_eq!(cpf.as_str(), "52998224725");
    assert_eq!(cpf.mascarado(), "***.982.247-**");
    for invalido in [
        "",
        "123",
        "11111111111",
        "52998224724",
        "52998224735",
        "5299822472x",
        "529982247250",
    ] {
        assert_eq!(
            Cpf::parse(invalido).expect_err(invalido).code,
            "ERR_CPF_INVALIDO"
        );
    }
}

#[test]
fn email_normaliza_e_rejeita() {
    assert_eq!(
        Email::parse(" Pessoa@Example.COM ")
            .expect("email")
            .as_str(),
        "pessoa@example.com"
    );
    let longo = format!("{}@example.com", "a".repeat(120));
    for invalido in [
        "",
        "semarroba",
        "@example.com",
        "a@b",
        "a@.com",
        "a@b.",
        "a@@b.com",
        "a b@c.com",
        &longo,
    ] {
        assert_eq!(
            Email::parse(invalido).expect_err(invalido).code,
            "ERR_EMAIL_INVALIDO"
        );
    }
}

#[test]
fn dinheiro_em_centavos() {
    assert_eq!(MoneyCentavos::new(0).expect("zero").get(), 0);
    assert_eq!(
        MoneyCentavos::positivo(15_000).expect("valor").get(),
        15_000
    );
    assert!(MoneyCentavos::positivo(0).is_err());
    assert!(MoneyCentavos::positivo(-1).is_err());
    assert!(MoneyCentavos::new(9_007_199_254_740_992).is_err());
}

#[test]
fn uuid_v7() {
    let id = seq_ids().uuid_v7();
    assert_eq!(id.get_version_num(), 7);
    assert_eq!(UuidV7::parse(&id.to_string()).expect("v7").get(), id);
    assert!(UuidV7::parse("d9b2d63d-a233-4123-847a-7090a0a5b1c2").is_err());
    assert!(UuidV7::parse(&id.simple().to_string()).is_err());
    assert!(UuidV7::parse("x").is_err());
    assert_eq!(
        DEFAULT_CHURCH_ID.to_string(),
        "01930000-0000-7000-8000-000000000001"
    );
    let gen_ids: UuidV7Gen = seq_ids();
    assert_ne!(gen_ids.uuid_v7(), gen_ids.uuid_v7());
}

#[test]
fn competencia_usa_sao_paulo() {
    // 02:00Z do dia 1 ainda é o último dia do mês anterior em São Paulo.
    let virada = instante("2027-01-01T02:00:00Z");
    assert_eq!(Competencia::atual(virada).as_str(), "2026-12");
    assert_eq!(hoje_sao_paulo(virada), "2026-12-31");
    let comp = Competencia::parse("2027-01").expect("competencia");
    assert!(comp.futura(virada));
    assert!(
        !Competencia::parse("2026-12")
            .expect("competencia")
            .futura(virada)
    );
    for invalida in ["2026-13", "2026-1", "202612", "2026-12-01"] {
        assert_eq!(
            Competencia::parse(invalida).expect_err(invalida).code,
            "ERR_COMPETENCIA_INVALIDA"
        );
    }
    assert!(data_iso_valida("2026-02-28"));
    assert!(!data_iso_valida("2026-02-30"));
    assert!(!data_iso_valida("2026-2-1"));
    assert_eq!(
        fmt_utc(instante("2026-12-14T09:00:00.500-03:00")),
        "2026-12-14T12:00:00Z"
    );
    assert!(parse_utc("ontem").is_none());
}

#[test]
fn erros_viram_corpo_semantico() {
    let body = AppError::regra("ERR_X").param("max", 3).to_body("t1");
    assert_eq!(body["code"], "ERR_X");
    assert_eq!(body["params"]["max"], 3);
    assert_eq!(body["trace_id"], "t1");
    assert!(body.get("fields").is_none());

    let erro = AppError::validacao(vec![FieldError::new("cpf", "ERR_CPF_INVALIDO")]);
    assert_eq!(erro.status, 422);
    assert_eq!(erro.to_body("t")["fields"][0]["field"], "cpf");

    let fixos = [
        (AppError::json_invalido(), 400),
        (AppError::nao_autenticado(), 401),
        (AppError::acesso_negado(), 403),
        (AppError::nao_encontrado(), 404),
        (AppError::conflito("ERR_C"), 409),
        (AppError::payload_grande(), 413),
        (AppError::interno(), 500),
        (AppError::funcionalidade_desabilitada(), 501),
        (AppError::banco_indisponivel(), 503),
    ];
    for (erro, status) in fixos {
        assert_eq!(erro.status, status, "{}", erro.code);
    }
}

#[test]
fn erros_de_banco_e_storage() {
    let casos = [
        (DbError::Unique("membros.cpf".into()), "ERR_CONFLITO"),
        (DbError::Check("x".into()), "ERR_RESTRICAO"),
        (DbError::ForeignKey, "ERR_REFERENCIA_INVALIDA"),
        (
            DbError::Trigger("ERR_COMPETENCIA_FECHADA".into()),
            "ERR_COMPETENCIA_FECHADA",
        ),
        (
            DbError::Trigger("ERR_LANCAMENTO_IMUTAVEL".into()),
            "ERR_LANCAMENTO_IMUTAVEL",
        ),
        (DbError::Trigger("ERR_OUTRO".into()), "ERR_INTERNO"),
        (DbError::Unavailable, "ERR_BANCO_INDISPONIVEL"),
        (DbError::Protocol("x".into()), "ERR_INTERNO"),
    ];
    for (erro, code) in casos {
        assert_eq!(AppError::from(erro).code, code);
    }
    assert_eq!(
        AppError::from(StorageError::InvalidKey).code,
        "ERR_ARQUIVO_INVALIDO"
    );
    assert_eq!(
        AppError::from(StorageError::Unavailable).code,
        "ERR_INTERNO"
    );
}

#[test]
fn stmt_e_row() {
    let stmt = Stmt::new("SELECT ?")
        .bind(1_i64)
        .bind(true)
        .bind("a")
        .bind(String::from("b"))
        .bind(DEFAULT_CHURCH_ID)
        .bind(None::<i64>)
        .bind(Some("c"));
    assert_eq!(stmt.args.len(), 7);
    assert_eq!(stmt.args[1], DbValue::Integer(1));
    assert_eq!(stmt.args[5], DbValue::Null);

    let linha = row(&[("t", "a".into()), ("i", 7_i64.into()), ("n", DbValue::Null)]);
    assert_eq!(linha.text("t").expect("t"), "a");
    assert_eq!(linha.int("i").expect("i"), 7);
    assert_eq!(linha.opt_text("n").expect("n"), None);
    assert_eq!(linha.opt_int("n").expect("n"), None);
    assert!(linha.text("n").is_err());
    assert!(linha.int("n").is_err());
    assert!(linha.text("i").is_err());
    assert!(linha.int("t").is_err());
    assert!(linha.text("ausente").is_err());
    assert!(linha.opt_int("ausente").is_err());
}

#[test]
fn log_nao_tem_texto_livre() {
    let evento = LogEvent {
        level: LogLevel::Warn,
        trace_id: "t".into(),
        user_id: None,
        code: Some("ERR_X"),
        route_pattern: "/api/membros/{id}",
        status: 404,
        duration_ms: 2,
    };
    let json: serde_json::Value = serde_json::from_str(&evento.to_json()).expect("json");
    assert_eq!(json["level"], "warn");
    assert_eq!(json["route_pattern"], "/api/membros/{id}");
}

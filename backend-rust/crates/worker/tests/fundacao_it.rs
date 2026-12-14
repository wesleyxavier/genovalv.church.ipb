//! `STRICT`, `CHECK`, chaves, transações, triggers, idempotência e `church_id`.

mod common;

use common::{AT, Igreja, stmt_membro};
use genova_core::application::ports::{DbError, IdempotencyOutcome, Stmt};
use genova_core::domain::rbac::Acao;
use genova_core::domain::shared::AppError;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::presentation::router::{HandlerFuture, HandlerInput};

async fn erro(igreja: &Igreja, stmt: Stmt) -> DbError {
    igreja
        .state
        .db
        .query(stmt)
        .await
        .expect_err("deveria falhar")
}

#[tokio::test(flavor = "current_thread")]
async fn restricoes_de_integridade() {
    let igreja = Igreja::nova().await;
    let membro = |perfil: &str, cpf| stmt_membro(igreja.id(), igreja.church_id, perfil, cpf);

    let check = erro(&igreja, membro("Root", None)).await;
    assert!(matches!(check, DbError::Check(_)), "{check:?}");

    let strict = Stmt::new("UPDATE membros SET ativo = 'sim' WHERE id = ?").bind(igreja.admin);
    let strict = erro(&igreja, strict).await;
    assert!(matches!(strict, DbError::Check(_)), "{strict:?}");

    igreja.membro("Membro", Some("52998224725")).await;
    let unico = erro(&igreja, membro("Membro", Some("52998224725"))).await;
    assert!(matches!(unico, DbError::Unique(_)), "{unico:?}");

    let fk = Stmt::new(
        "INSERT INTO celula_membros (celula_id, membro_id, church_id, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(igreja.id())
    .bind(igreja.admin)
    .bind(igreja.church_id)
    .bind(AT);
    assert_eq!(erro(&igreja, fk).await, DbError::ForeignKey);
}

#[tokio::test(flavor = "current_thread")]
async fn transacao_confirma_tudo_ou_nada() {
    let igreja = Igreja::nova().await;
    let membro = || stmt_membro(igreja.id(), igreja.church_id, "Membro", None);

    let invalido = stmt_membro(igreja.id(), igreja.church_id, "Root", None);
    let erro = igreja.state.db.transaction(vec![membro(), invalido]).await;
    assert!(matches!(erro, Err(DbError::Check(_))), "{erro:?}");
    assert_eq!(igreja.contar("membros").await, 1);

    // O banco continua utilizável depois do rollback.
    let ok = igreja
        .state
        .db
        .transaction(vec![membro(), membro()])
        .await
        .expect("commit");
    assert_eq!(
        ok.iter().map(|r| r.rows_affected).collect::<Vec<_>>(),
        [1, 1]
    );
    assert_eq!(igreja.contar("membros").await, 3);

    let batch = igreja
        .state
        .db
        .batch(vec![
            Stmt::new("SELECT 1 AS um"),
            Stmt::new("SELECT 2 AS um"),
        ])
        .await;
    assert_eq!(batch.expect("batch")[1].rows[0].int("um").expect("um"), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn lancamentos_sao_imutaveis_e_respeitam_o_fechamento() {
    let igreja = Igreja::nova().await;
    let fundo = igreja.id();
    igreja
        .exec(
            Stmt::new("INSERT INTO fundos (id, church_id, codigo, nome) VALUES (?, ?, 'GERAL', 'Fundo Geral')")
                .bind(fundo)
                .bind(igreja.church_id),
        )
        .await;
    let lancamento = |competencia: &str| {
        Stmt::new(
            "INSERT INTO lancamentos_financeiros (id, church_id, fundo_id, competencia, tipo, categoria, \
             valor_centavos, descricao, criado_por, created_at) \
             VALUES (?, ?, ?, ?, 'ENTRADA', 'OFERTA', 100, 'Oferta ficticia', ?, ?)",
        )
        .bind(igreja.id())
        .bind(igreja.church_id)
        .bind(fundo)
        .bind(competencia)
        .bind(igreja.admin)
        .bind(AT)
    };
    igreja.exec(lancamento("2026-12")).await;

    for sql in [
        "UPDATE lancamentos_financeiros SET valor_centavos = 1 WHERE church_id = ?",
        "DELETE FROM lancamentos_financeiros WHERE church_id = ?",
    ] {
        let e = erro(&igreja, Stmt::new(sql).bind(igreja.church_id)).await;
        assert_eq!(AppError::from(e).code, "ERR_LANCAMENTO_IMUTAVEL");
    }

    igreja
        .exec(
            Stmt::new(
                "INSERT INTO fechamentos_mensais VALUES (?, '2026-11', 0, 0, 0, 0, ?, '2026-12-01T00:00:00Z')",
            )
            .bind(igreja.church_id)
            .bind(igreja.admin),
        )
        .await;
    let e = erro(&igreja, lancamento("2026-11")).await;
    assert_eq!(AppError::from(e).code, "ERR_COMPETENCIA_FECHADA");
    assert_eq!(igreja.contar("lancamentos_financeiros").await, 1);
}

/// Handler de mutação usado para provar a idempotência no banco real.
fn criar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = i.state.ids.uuid_v7();
        i.state
            .db
            .query(stmt_membro(id, i.ctx.church_id, "Membro", None))
            .await?;
        Ok(HttpResponse::created(id))
    })
}

#[tokio::test(flavor = "current_thread")]
async fn idempotencia_executa_uma_vez() {
    let igreja = Igreja::nova().await;
    let mut app = App::new(igreja.state.clone());
    app.router.post("/api/teste", Acao::MembroEditar, criar);
    let chave = igreja.id().to_string();
    let req = |corpo: &str| {
        igreja
            .como_admin(Method::Post, "/api/teste")
            .header_value("idempotency-key", &chave)
            .json_body(&serde_json::json!({ "v": corpo }))
    };

    let primeira = app.handle(req("a")).await;
    let repetida = app.handle(req("a")).await;
    assert_eq!(primeira.status, 201);
    assert_eq!(repetida.status, 201);
    assert_eq!(primeira.body_json(), repetida.body_json());
    assert_eq!(igreja.contar("membros").await, 2);

    let outra = app.handle(req("b")).await;
    assert_eq!(outra.body_json()["code"], "ERR_IDEMPOTENCY_KEY_REUSADA");

    // Concorrentes: somente uma reserva a chave.
    let port = &igreja.state.idempotency;
    let (nova, user, hash) = (
        igreja.id().to_string(),
        igreja.admin.to_string(),
        "0".repeat(64),
    );
    assert_eq!(
        port.claim(&nova, &user, &hash).await,
        Ok(IdempotencyOutcome::Nova)
    );
    assert_eq!(
        port.claim(&nova, &user, &hash).await,
        Ok(IdempotencyOutcome::EmAndamento)
    );
    port.release(&nova, &user).await.expect("release");
    assert_eq!(
        port.claim(&nova, &user, &hash).await,
        Ok(IdempotencyOutcome::Nova)
    );

    // Expirada depois de 7 dias: a chave volta a ser nova.
    igreja.fakes.clock.advance(chrono::Duration::days(8));
    assert_eq!(
        port.claim(&nova, &user, &hash).await,
        Ok(IdempotencyOutcome::Nova)
    );
}

#[tokio::test(flavor = "current_thread")]
async fn dados_de_outra_igreja_sao_invisiveis() {
    let a = Igreja::nova().await;
    let b = Igreja::nova().await;

    // Usuário de B não autentica no contexto de A.
    let req = HttpRequest::new(Method::Get, "/api/auth/me")
        .header_value("x-dev-user-id", &b.admin.to_string());
    assert_eq!(a.enviar(req).await.status, 401);

    let lista = a
        .enviar(HttpRequest::new(Method::Get, "/api/auth/dev-usuarios"))
        .await;
    let items = lista.body_json()["items"].clone();
    assert_eq!(items.as_array().map(Vec::len), Some(1));
    assert_eq!(items[0]["id"], a.admin.to_string());
}

#[tokio::test(flavor = "current_thread")]
async fn banco_fora_do_ar_responde_503() {
    let mut igreja = Igreja::nova().await;
    let ok = igreja
        .enviar(HttpRequest::new(Method::Get, "/api/health"))
        .await;
    assert_eq!(ok.status, 200);

    igreja.state.db = common::db_em("http://127.0.0.1:1");
    let res = igreja
        .enviar(HttpRequest::new(Method::Get, "/api/health"))
        .await;
    assert_eq!(res.status, 503);
    assert_eq!(res.body_json()["code"], "ERR_BANCO_INDISPONIVEL");
}

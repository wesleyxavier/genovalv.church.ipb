//! Membros e LGPD contra um `sqld` real: auditoria, escopo, CPF, anonimização e retenção.

mod common;

use common::{AT, Igreja};
use genova_core::application::membros::rotina_diaria;
use genova_core::application::ports::Stmt;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use serde_json::{Value, json};
use uuid::Uuid;

const CPF: &str = "52998224725";

async fn como(igreja: &Igreja, quem: Uuid, method: Method, path: &str) -> HttpResponse {
    let req = HttpRequest::new(method, path).header_value("x-dev-user-id", &quem.to_string());
    igreja.enviar(req).await
}

async fn get(igreja: &Igreja, quem: Uuid, path: &str) -> HttpResponse {
    como(igreja, quem, Method::Get, path).await
}

async fn post(igreja: &Igreja, quem: Uuid, path: &str) -> HttpResponse {
    como(igreja, quem, Method::Post, path).await
}

async fn corpo(
    igreja: &Igreja,
    quem: Uuid,
    method: Method,
    path: &str,
    body: &Value,
) -> HttpResponse {
    let req = HttpRequest::new(method, path)
        .header_value("x-dev-user-id", &quem.to_string())
        .json_body(body);
    igreja.enviar(req).await
}

fn novo(nome: &str, cpf: Option<&str>) -> Value {
    json!({
        "nome_completo": nome,
        "nome_exibicao": "Exemplo",
        "cpf": cpf,
        "telefone": "11900000000",
        "email": "novo@example.com",
        "consentimento_lgpd_versao": "1.0"
    })
}

async fn cadastrar(igreja: &Igreja, nome: &str, cpf: Option<&str>) -> Uuid {
    let res = corpo(
        igreja,
        igreja.admin,
        Method::Post,
        "/api/membros",
        &novo(nome, cpf),
    )
    .await;
    assert_eq!(res.status, 201, "{:?}", res.body_json());
    res.body_json()["id"]
        .as_str()
        .and_then(|v| v.parse().ok())
        .expect("id")
}

async fn consultar(igreja: &Igreja, sql: &str, id: Uuid) -> i64 {
    let stmt = Stmt::new(sql).bind(id);
    let result = igreja.state.db.query(stmt).await.expect("sql");
    result.rows[0].int("n").expect("n")
}

async fn auditorias(igreja: &Igreja, alvo: Uuid) -> i64 {
    let sql = "SELECT COUNT(*) AS n FROM auditoria_acesso_dados WHERE target_membro_id = ?";
    consultar(igreja, sql, alvo).await
}

/// Turma, célula e ministério liderados por `lider`, com `membro` vinculado.
async fn vincular(igreja: &Igreja, lider: Uuid, membro: Uuid) {
    let (classe, celula, igreja_id) = (igreja.id(), igreja.id(), igreja.church_id);
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO ebd_classes (id, church_id, nome, professor_id, created_at, updated_at) \
                 VALUES (?, ?, 'Adultos', ?, ?, ?)",
            )
            .bind(classe)
            .bind(igreja_id)
            .bind(lider)
            .bind(AT)
            .bind(AT),
        )
        .await;
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO ebd_matriculas (classe_id, membro_id, church_id, created_at) VALUES (?, ?, ?, ?)",
            )
            .bind(classe)
            .bind(membro)
            .bind(igreja_id)
            .bind(AT),
        )
        .await;
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO celulas (id, church_id, nome, lider_id, anfitriao_nome, dia_semana, horario, created_at, updated_at) \
                 VALUES (?, ?, 'Célula Exemplo', ?, 'Anfitrião', 3, '20:00', ?, ?)",
            )
            .bind(celula)
            .bind(igreja_id)
            .bind(lider)
            .bind(AT)
            .bind(AT),
        )
        .await;
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO celula_membros (celula_id, membro_id, church_id, created_at) VALUES (?, ?, ?, ?)",
            )
            .bind(celula)
            .bind(membro)
            .bind(igreja_id)
            .bind(AT),
        )
        .await;
    for (tabela, quem) in [
        ("ministerio_lideres", lider),
        ("ministerio_membros", membro),
    ] {
        let sql = format!(
            "INSERT INTO {tabela} (church_id, ministerio, membro_id, created_at) VALUES (?, 'Louvor', ?, ?)"
        );
        igreja
            .exec(Stmt::new(sql).bind(igreja_id).bind(quem).bind(AT))
            .await;
    }
    let chamada = igreja.id();
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO ebd_chamadas (id, church_id, classe_id, data_aula, registrado_por, created_at, updated_at) \
                 VALUES (?, ?, ?, '2026-12-13', ?, ?, ?)",
            )
            .bind(chamada)
            .bind(igreja_id)
            .bind(classe)
            .bind(lider)
            .bind(AT)
            .bind(AT),
        )
        .await;
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO ebd_presencas (chamada_id, membro_id, presente, updated_at) VALUES (?, ?, 1, ?)",
            )
            .bind(chamada)
            .bind(membro)
            .bind(AT),
        )
        .await;
    // Fundo exclusivo da igreja do teste: os do seed pertencem à igreja padrão.
    let fundo = igreja.id();
    igreja
        .exec(
            Stmt::new("INSERT INTO fundos (id, church_id, codigo, nome) VALUES (?, ?, 'GERAL', 'Fundo Geral')")
                .bind(fundo)
                .bind(igreja_id),
        )
        .await;
    igreja
        .exec(
            Stmt::new(
                "INSERT INTO lancamentos_financeiros (id, church_id, fundo_id, competencia, tipo, categoria, \
                 valor_centavos, descricao, membro_id, criado_por, created_at) \
                 VALUES (?, ?, ?, '2026-12', 'ENTRADA', 'DIZIMO', 1000, 'Contribuição de teste', ?, ?, ?)",
            )
            .bind(igreja.id())
            .bind(igreja_id)
            .bind(fundo)
            .bind(membro)
            .bind(lider)
            .bind(AT),
        )
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn cadastro_cpf_unico_por_igreja_e_busca_literal() {
    let igreja = Igreja::nova().await;
    cadastrar(&igreja, "Ana 100% Exemplo", Some(CPF)).await;
    cadastrar(&igreja, "Bruno_Exemplo", None).await;

    let repetido = corpo(
        &igreja,
        igreja.admin,
        Method::Post,
        "/api/membros",
        &novo("Carla", Some(CPF)),
    )
    .await;
    assert_eq!(repetido.status, 409);
    assert_eq!(repetido.body_json()["code"], "ERR_CPF_DUPLICADO");

    // Outra igreja pode usar o mesmo CPF.
    let outra = Igreja::nova().await;
    cadastrar(&outra, "Ana Exemplo", Some(CPF)).await;

    for (busca, total) in [("100%", 1), ("o_E", 1), ("'", 0), ("%", 1), ("novo@", 2)] {
        let req = igreja
            .como_admin(Method::Get, "/api/membros")
            .query_value("q", busca);
        let body = igreja.enviar(req).await.body_json();
        assert_eq!(body["total"], total, "{busca}: {body}");
    }
    let body = get(&igreja, igreja.admin, "/api/membros").await.body_json();
    assert_eq!(body["total"], 3);
    assert_eq!(body["items"][0]["cpf_mascarado"], "***.982.247-**");
    assert!(!body.to_string().contains(CPF));
    let total = "SELECT COUNT(*) AS n FROM auditoria_acesso_dados WHERE church_id = ?";
    assert_eq!(consultar(&igreja, total, igreja.church_id).await, 0);
}

#[tokio::test(flavor = "current_thread")]
async fn ficha_audita_e_respeita_escopo() {
    let igreja = Igreja::nova().await;
    let alvo = cadastrar(&igreja, "Alvo Exemplo", Some(CPF)).await;
    let professor = igreja.membro("ProfessorEBD", None).await;
    let lider_celula = igreja.membro("LiderCelula", None).await;
    let lider_min = igreja.membro("LiderMinisterio", None).await;
    let comum = igreja.membro("Membro", None).await;
    vincular(&igreja, professor, alvo).await;
    let path = format!("/api/membros/{alvo}");

    let res = get(&igreja, igreja.admin, &path).await;
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    let body = res.body_json();
    assert_eq!(body["cpf"], CPF);
    assert_eq!(body["vinculos"]["turmas"][0], "Adultos");
    assert_eq!(body["vinculos"]["celulas"][0], "Célula Exemplo");
    assert_eq!(body["vinculos"]["ministerios"][0], "Louvor");
    assert_eq!(auditorias(&igreja, alvo).await, 1);

    // O titular vê os próprios dados, com auditoria.
    assert_eq!(get(&igreja, alvo, &path).await.body_json()["cpf"], CPF);
    assert_eq!(auditorias(&igreja, alvo).await, 2);

    // Professor: somente básico, somente a própria turma.
    let basico = get(&igreja, professor, &path).await.body_json();
    assert_eq!(basico["id"], alvo.to_string());
    assert!(basico.get("cpf").is_none() && basico.get("email").is_none());
    assert_eq!(auditorias(&igreja, alvo).await, 2);
    let lista = get(&igreja, professor, "/api/membros").await.body_json();
    assert_eq!(lista["total"], 2, "{lista}");

    // Líderes sem vínculo com o alvo não o enxergam.
    for quem in [lider_celula, lider_min, comum] {
        assert_eq!(get(&igreja, quem, &path).await.status, 404);
        let lista = get(&igreja, quem, "/api/membros").await.body_json();
        assert_eq!(lista["total"], 1, "somente o próprio");
    }

    // Membro sem CPF e telefone: nada sensível, nada a auditar.
    let res = get(&igreja, igreja.admin, &format!("/api/membros/{comum}")).await;
    assert_eq!(res.status, 200);
    assert_eq!(auditorias(&igreja, comum).await, 0);

    // Outra igreja não encontra o registro nem audita.
    let outra = Igreja::nova().await;
    assert_eq!(get(&outra, outra.admin, &path).await.status, 404);
    assert_eq!(auditorias(&igreja, alvo).await, 2);
}

#[tokio::test(flavor = "current_thread")]
async fn escopos_de_celula_e_equipe() {
    let igreja = Igreja::nova().await;
    let alvo = cadastrar(&igreja, "Alvo Exemplo", None).await;
    let lider = igreja.membro("LiderCelula", None).await;
    vincular(&igreja, lider, alvo).await;
    assert_eq!(
        get(&igreja, lider, "/api/membros").await.body_json()["total"],
        2
    );
    igreja
        .exec(Stmt::new("UPDATE membros SET perfil = 'LiderMinisterio' WHERE id = ?").bind(lider))
        .await;
    assert_eq!(
        get(&igreja, lider, "/api/membros").await.body_json()["total"],
        2
    );
}

#[tokio::test(flavor = "current_thread")]
async fn inativacao_protecoes_e_reativacao() {
    let igreja = Igreja::nova().await;
    let alvo = cadastrar(&igreja, "Alvo Exemplo", None).await;
    let secretaria = igreja.membro("Secretaria", None).await;
    let admin = format!("/api/membros/{}", igreja.admin);

    let proprio = post(&igreja, igreja.admin, &format!("{admin}/inativacao")).await;
    assert_eq!(proprio.body_json()["code"], "ERR_OPERACAO_PROTEGIDA");
    assert_eq!(
        post(&igreja, secretaria, &format!("{admin}/anonimizacao"))
            .await
            .status,
        403
    );
    let rebaixar = json!({ "nome_completo": "Pessoa Exemplo", "nome_exibicao": "Exemplo", "perfil": "Membro" });
    let res = corpo(&igreja, igreja.admin, Method::Put, &admin, &rebaixar).await;
    assert_eq!(res.body_json()["code"], "ERR_OPERACAO_PROTEGIDA");

    let path = format!("/api/membros/{alvo}");
    let res = post(&igreja, secretaria, &format!("{path}/inativacao")).await;
    assert_eq!(res.status, 204);
    let ficha = get(&igreja, secretaria, &path).await.body_json();
    assert_eq!(ficha["ativo"], false);
    assert_eq!(ficha["retencao_ate"], "2028-12-13T12:00:00Z");

    let res = post(&igreja, secretaria, &format!("{path}/reativacao")).await;
    assert_eq!(res.status, 204);
    let ficha = get(&igreja, secretaria, &path).await.body_json();
    assert_eq!(ficha["ativo"], true);
    assert!(ficha["retencao_ate"].is_null());
}

#[tokio::test(flavor = "current_thread")]
async fn anonimizacao_preserva_historico() {
    let igreja = Igreja::nova().await;
    let alvo = cadastrar(&igreja, "Alvo Exemplo", Some(CPF)).await;
    let professor = igreja.membro("ProfessorEBD", None).await;
    vincular(&igreja, professor, alvo).await;
    let path = format!("/api/membros/{alvo}");

    let res = post(&igreja, igreja.admin, &format!("{path}/anonimizacao")).await;
    assert_eq!(res.status, 204);
    let ficha = get(&igreja, igreja.admin, &path).await.body_json();
    assert_eq!(ficha["nome_completo"], "Membro Anonimizado");
    assert_eq!(ficha["nome_exibicao"], "Anonimizado");
    for campo in ["cpf", "telefone", "email", "data_batismo"] {
        assert!(ficha[campo].is_null(), "{campo}");
    }
    assert_eq!(ficha["vinculos"]["turmas"], json!([]));
    assert_eq!(ficha["vinculos"]["celulas"], json!([]));
    assert_eq!(ficha["vinculos"]["ministerios"], json!([]));
    let presencas = "SELECT COUNT(*) AS n FROM ebd_presencas WHERE membro_id = ?";
    assert_eq!(consultar(&igreja, presencas, alvo).await, 1);
    let lancamentos = "SELECT COUNT(*) AS n FROM lancamentos_financeiros WHERE membro_id = ?";
    assert_eq!(consultar(&igreja, lancamentos, alvo).await, 1);
    // Vínculos de outras pessoas permanecem.
    let lideres = "SELECT COUNT(*) AS n FROM ministerio_lideres WHERE membro_id = ?";
    assert_eq!(consultar(&igreja, lideres, professor).await, 1);

    for sufixo in ["anonimizacao", "reativacao", "inativacao"] {
        let res = post(&igreja, igreja.admin, &format!("{path}/{sufixo}")).await;
        assert_eq!(
            res.body_json()["code"],
            "ERR_MEMBRO_ANONIMIZADO",
            "{sufixo}"
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn exportacao_consolida_e_audita() {
    let igreja = Igreja::nova().await;
    let alvo = cadastrar(&igreja, "Alvo Exemplo", Some(CPF)).await;
    let professor = igreja.membro("ProfessorEBD", None).await;
    vincular(&igreja, professor, alvo).await;
    let path = format!("/api/membros/{alvo}/exportacao-lgpd");

    let res = get(&igreja, alvo, &path).await;
    assert_eq!(res.status, 200, "{:?}", res.body_json());
    let body = res.body_json();
    assert_eq!(body["cadastro"]["cpf"], CPF);
    assert_eq!(body["presencas"][0]["classe"], "Adultos");
    assert_eq!(body["contribuicoes"][0]["valor_centavos"], 1000);
    assert_eq!(body["contribuicoes"][0]["estornado"], false);
    assert_eq!(auditorias(&igreja, alvo).await, 1);

    assert_eq!(get(&igreja, professor, &path).await.status, 404);
    assert_eq!(auditorias(&igreja, alvo).await, 1);
}

#[tokio::test(flavor = "current_thread")]
async fn rotina_anonimiza_somente_retencao_vencida() {
    let igreja = Igreja::nova().await;
    let vencido = cadastrar(&igreja, "Vencido Exemplo", None).await;
    let no_prazo = cadastrar(&igreja, "No Prazo Exemplo", None).await;
    for (id, ate) in [
        (vencido, "2026-12-01T00:00:00Z"),
        (no_prazo, "2027-01-01T00:00:00Z"),
    ] {
        igreja
            .exec(
                Stmt::new("UPDATE membros SET ativo = 0, retencao_ate = ? WHERE id = ?")
                    .bind(ate)
                    .bind(id),
            )
            .await;
    }
    assert_eq!(rotina_diaria(&igreja.state).await, Ok(1));
    assert_eq!(rotina_diaria(&igreja.state).await, Ok(0));
    let anonimizado =
        "SELECT COUNT(*) AS n FROM membros WHERE id = ? AND anonimizado_em IS NOT NULL";
    assert_eq!(consultar(&igreja, anonimizado, vencido).await, 1);
    assert_eq!(consultar(&igreja, anonimizado, no_prazo).await, 0);
}

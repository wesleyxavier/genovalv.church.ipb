//! EBD contra um `sqld` real: escopo, matrículas, LWW, idempotência, oferta e rollback.

mod common;

use common::Igreja;
use genova_core::application::ports::Stmt;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use serde_json::{Value, json};
use uuid::Uuid;

/// Data passada em relação ao relógio fixo dos testes (2026-12-14).
const DOMINGO: &str = "2026-12-13";
const T1: &str = "2026-12-13T12:00:00Z";
const T2: &str = "2026-12-13T12:05:00Z";
const T3: &str = "2026-12-13T12:10:00Z";

async fn chamar(
    igreja: &Igreja,
    quem: Uuid,
    method: Method,
    path: &str,
    body: Option<&Value>,
) -> HttpResponse {
    let mut req = HttpRequest::new(method, path).header_value("x-dev-user-id", &quem.to_string());
    if let Some(body) = body {
        req = req.json_body(body);
    }
    igreja.enviar(req).await
}

struct Turma {
    igreja: Igreja,
    professor: Uuid,
    alunos: [Uuid; 2],
    classe: Uuid,
}

impl Turma {
    async fn nova() -> Self {
        let igreja = Igreja::nova().await;
        let professor = igreja.membro("ProfessorEBD", None).await;
        let alunos = [
            igreja.membro("Membro", None).await,
            igreja.membro("Membro", None).await,
        ];
        let corpo = json!({ "nome": "Adultos", "faixa_etaria": "18+", "professor_id": professor });
        let res = chamar(
            &igreja,
            igreja.admin,
            Method::Post,
            "/api/ebd/classes",
            Some(&corpo),
        )
        .await;
        assert_eq!(res.status, 201, "{:?}", res.body_json());
        let classe: Uuid = res.body_json()["id"]
            .as_str()
            .and_then(|v| v.parse().ok())
            .expect("id");
        let turma = Self {
            igreja,
            professor,
            alunos,
            classe,
        };
        for aluno in turma.alunos {
            assert_eq!(turma.matricula(Method::Put, aluno).await.status, 204);
        }
        turma
    }

    async fn matricula(&self, method: Method, aluno: Uuid) -> HttpResponse {
        let path = format!("/api/ebd/classes/{}/matriculas/{aluno}", self.classe);
        chamar(&self.igreja, self.igreja.admin, method, &path, None).await
    }

    fn caminho(&self) -> String {
        format!("/api/ebd/classes/{}/chamadas/{DOMINGO}", self.classe)
    }

    async fn gravar_como(&self, quem: Uuid, chave: Uuid, corpo: &Value) -> HttpResponse {
        let req = HttpRequest::new(Method::Put, &self.caminho())
            .header_value("x-dev-user-id", &quem.to_string())
            .header_value("idempotency-key", &chave.to_string())
            .json_body(corpo);
        self.igreja.enviar(req).await
    }

    async fn gravar(&self, corpo: &Value) -> Value {
        let res = self
            .gravar_como(self.professor, self.igreja.id(), corpo)
            .await;
        assert_eq!(res.status, 200, "{:?}", res.body_json());
        res.body_json()
    }

    async fn contar(&self, sql: &str) -> i64 {
        let stmt = Stmt::new(sql).bind(self.igreja.church_id);
        let result = self.igreja.state.db.query(stmt).await.expect("sql");
        result.rows[0].int("n").expect("n")
    }

    async fn pendencia(&self) -> Option<i64> {
        let stmt =
            Stmt::new("SELECT valor_centavos AS n FROM ofertas_ebd_pendentes WHERE church_id = ?")
                .bind(self.igreja.church_id);
        let result = self.igreja.state.db.query(stmt).await.expect("sql");
        result.rows.first().map(|r| r.int("n").expect("n"))
    }
}

fn presenca(aluno: Uuid, presente: bool, em: &str) -> Value {
    json!({ "membro_id": aluno, "presente": presente, "updated_at": em })
}

fn marcado(valor: i64, em: &str) -> Value {
    json!({ "valor": valor, "updated_at": em })
}

fn presente(chamada: &Value, aluno: Uuid) -> bool {
    chamada["presencas"]
        .as_array()
        .and_then(|p| p.iter().find(|p| p["membro_id"] == aluno.to_string()))
        .and_then(|p| p["presente"].as_bool())
        .expect("presenca")
}

#[tokio::test]
async fn lww_por_campo_e_por_presenca_em_uma_unica_chamada() {
    let t = Turma::nova().await;
    let [a, b] = t.alunos;

    // Primeiro aparelho: presença de A, visitantes e oferta.
    t.gravar(&json!({
        "presencas": [presenca(a, true, T2), presenca(b, false, "1970-01-01T00:00:00Z")],
        "visitantes_qtd": marcado(2, T2),
        "oferta_centavos": marcado(1500, T2),
    }))
    .await;
    // Segundo aparelho: outros campos, e um valor antigo que chega depois.
    let res = t
        .gravar(&json!({
            "presencas": [presenca(a, false, T1), presenca(b, true, T1)],
            "visitantes_qtd": marcado(9, T1),
            "biblias_qtd": marcado(5, T1),
        }))
        .await;
    let chamada = &res["chamada"];
    assert!(presente(chamada, a), "valor antigo não sobrescreve");
    assert!(presente(chamada, b), "marcação real vence o padrão");
    assert_eq!(chamada["visitantes_qtd"]["valor"], 2);
    assert_eq!(chamada["biblias_qtd"]["valor"], 5);
    assert_eq!(chamada["oferta_centavos"]["valor"], 1500);

    // Empate mantém o gravado; instante mais novo vence; futuro é limitado ao servidor.
    let res = t
        .gravar(&json!({
            "presencas": [presenca(a, false, T2), presenca(b, false, T3)],
            "visitantes_qtd": marcado(7, "2099-01-01T00:00:00Z"),
        }))
        .await;
    assert!(presente(&res["chamada"], a));
    assert!(!presente(&res["chamada"], b));
    assert_eq!(res["chamada"]["visitantes_qtd"]["valor"], 7);
    assert_eq!(
        res["chamada"]["visitantes_qtd"]["updated_at"],
        "2026-12-14T12:00:00.000Z"
    );

    assert_eq!(
        t.contar("SELECT COUNT(*) AS n FROM ebd_chamadas WHERE church_id = ?")
            .await,
        1
    );
    let historico = format!("/api/ebd/classes/{}/chamadas", t.classe);
    let res = chamar(&t.igreja, t.professor, Method::Get, &historico, None).await;
    assert_eq!(res.body_json()["total"], 1);
    assert_eq!(res.body_json()["items"][0]["presentes"], 1);
    assert_eq!(res.body_json()["items"][0]["total"], 2);
}

#[tokio::test]
async fn oferta_pendente_atualiza_zera_e_confirmada_nao_muda() {
    let t = Turma::nova().await;
    let oferta = |valor, em| json!({ "oferta_centavos": marcado(valor, em) });

    t.gravar(&oferta(1000, T1)).await;
    assert_eq!(t.pendencia().await, Some(1000));
    t.gravar(&oferta(1200, T2)).await;
    assert_eq!(t.pendencia().await, Some(1200));
    t.gravar(&oferta(0, T3)).await;
    assert_eq!(t.pendencia().await, None);

    t.gravar(&oferta(800, "2026-12-13T13:00:00Z")).await;
    t.igreja
        .exec(
            Stmt::new("UPDATE ofertas_ebd_pendentes SET status = 'CONFIRMADA' WHERE church_id = ?")
                .bind(t.igreja.church_id),
        )
        .await;
    let res = t
        .gravar(&json!({
            "oferta_centavos": marcado(9999, "2026-12-13T14:00:00Z"),
            "revistas_qtd": marcado(3, "2026-12-13T14:00:00Z"),
        }))
        .await;
    assert_eq!(res["warnings"], json!(["WARN_OFERTA_JA_CONFIRMADA"]));
    assert_eq!(res["chamada"]["oferta_centavos"]["valor"], 800);
    assert_eq!(res["chamada"]["revistas_qtd"]["valor"], 3);
    assert_eq!(res["chamada"]["oferta_status"], "CONFIRMADA");
    assert_eq!(t.pendencia().await, Some(800));
    assert_eq!(
        t.contar("SELECT COUNT(*) AS n FROM lancamentos_financeiros WHERE church_id = ?")
            .await,
        0
    );
}

#[tokio::test]
async fn reenvio_com_a_mesma_chave_nao_duplica() {
    let t = Turma::nova().await;
    let chave = t.igreja.id();
    let corpo = json!({
        "presencas": [presenca(t.alunos[0], true, T1)],
        "oferta_centavos": marcado(500, T1),
    });
    let primeira = t.gravar_como(t.professor, chave, &corpo).await;
    let segunda = t.gravar_como(t.professor, chave, &corpo).await;
    assert_eq!((primeira.status, segunda.status), (200, 200));
    assert_eq!(primeira.body_json(), segunda.body_json());
    for tabela in ["ebd_chamadas", "ofertas_ebd_pendentes"] {
        let sql = format!("SELECT COUNT(*) AS n FROM {tabela} WHERE church_id = ?");
        assert_eq!(t.contar(&sql).await, 1, "{tabela}");
    }
    let outra = t
        .gravar_como(
            t.professor,
            chave,
            &json!({ "visitantes_qtd": marcado(1, T2) }),
        )
        .await;
    assert_eq!(outra.body_json()["code"], "ERR_IDEMPOTENCY_KEY_REUSADA");
}

#[tokio::test]
async fn turma_alheia_outra_igreja_e_dados_invalidos_nao_gravam() {
    let t = Turma::nova().await;
    let outro = t.igreja.membro("ProfessorEBD", None).await;
    let corpo = json!({ "presencas": [presenca(t.alunos[0], true, T1)] });

    let res = t.gravar_como(outro, t.igreja.id(), &corpo).await;
    assert_eq!(res.status, 404);
    let res = chamar(&t.igreja, outro, Method::Get, &t.caminho(), None).await;
    assert_eq!(res.status, 404);
    let res = chamar(
        &t.igreja,
        outro,
        Method::Get,
        "/api/ebd/offline-pacote",
        None,
    )
    .await;
    assert_eq!(res.body_json()["classes"], json!([]));

    let estranho = Igreja::nova().await;
    let res = chamar(&estranho, estranho.admin, Method::Get, &t.caminho(), None).await;
    assert_eq!(res.status, 404, "outra igreja");
    let fora = estranho.admin;
    assert_eq!(t.matricula(Method::Put, fora).await.status, 422);

    let naoaluno = t.igreja.membro("Membro", None).await;
    let res = t
        .gravar_como(
            t.professor,
            t.igreja.id(),
            &json!({ "presencas": [presenca(t.alunos[0], true, T1), presenca(naoaluno, true, T1)] }),
        )
        .await;
    assert_eq!(res.body_json()["code"], "ERR_ALUNO_NAO_MATRICULADO");
    let res = t
        .gravar_como(
            t.professor,
            t.igreja.id(),
            &json!({ "biblias_qtd": marcado(-1, T1) }),
        )
        .await;
    assert_eq!(res.status, 422);
    assert_eq!(
        t.contar("SELECT COUNT(*) AS n FROM ebd_chamadas WHERE church_id = ?")
            .await,
        0
    );

    let corpo = json!({ "nome": "Sem professor", "professor_id": fora });
    let res = chamar(
        &t.igreja,
        t.igreja.admin,
        Method::Post,
        "/api/ebd/classes",
        Some(&corpo),
    )
    .await;
    assert_eq!(res.status, 422);
    let res = chamar(
        &t.igreja,
        t.professor,
        Method::Post,
        "/api/ebd/classes",
        Some(&corpo),
    )
    .await;
    assert_eq!(res.status, 403);
}

#[tokio::test]
async fn matriculas_classes_e_pacote_offline() {
    let t = Turma::nova().await;
    let [a, b] = t.alunos;
    assert_eq!(t.matricula(Method::Put, a).await.status, 204, "repetida");
    assert_eq!(
        t.contar("SELECT COUNT(*) AS n FROM ebd_matriculas WHERE church_id = ?")
            .await,
        2
    );
    t.gravar(&json!({
        "presencas": [presenca(a, true, T1), presenca(b, true, T1)],
        "biblias_qtd": marcado(2, T1),
    }))
    .await;

    let res = chamar(
        &t.igreja,
        t.professor,
        Method::Get,
        "/api/ebd/offline-pacote",
        None,
    )
    .await;
    let pacote = res.body_json();
    assert_eq!(pacote["classes"][0]["total_alunos"], 2);
    assert_eq!(
        pacote["classes"][0]["alunos"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(pacote["chamadas"][0]["biblias_qtd"]["valor"], 2);
    assert!(presente(&pacote["chamadas"][0], b));

    assert_eq!(t.matricula(Method::Delete, b).await.status, 204);
    assert_eq!(t.matricula(Method::Delete, b).await.status, 204);
    let detalhe = format!("/api/ebd/classes/{}", t.classe);
    let res = chamar(&t.igreja, t.professor, Method::Get, &detalhe, None).await;
    assert_eq!(res.body_json()["total_alunos"], 1);

    // Desativada: some para o professor na lista, continua para quem gerencia.
    let corpo = json!({ "nome": "Adultos", "professor_id": t.professor, "ativa": false });
    let res = chamar(
        &t.igreja,
        t.igreja.admin,
        Method::Put,
        &detalhe,
        Some(&corpo),
    )
    .await;
    assert_eq!(res.status, 204, "{:?}", res.body_json());
    for (quem, esperado) in [(t.professor, 0), (t.igreja.admin, 1)] {
        let res = chamar(&t.igreja, quem, Method::Get, "/api/ebd/classes", None).await;
        assert_eq!(
            res.body_json()["items"].as_array().map(Vec::len),
            Some(esperado)
        );
    }
}

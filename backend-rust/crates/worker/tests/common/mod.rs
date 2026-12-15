//! Apoio dos testes de integração: o `App` do core sobre um `sqld` real.
//! Cada teste usa um `church_id` próprio (design D36).
#![allow(dead_code)]

use std::io::Read;
use std::process::{Command, Output};
use std::rc::Rc;
use std::sync::Once;

use async_trait::async_trait;
use genova_core::application::ids::UuidV7Gen;
use genova_core::application::ports::{
    DbPort, HttpTransport, IdPort, RandomPort, Stmt, TransportError,
};
use genova_core::application::{AppState, DevAuthConfig};
use genova_core::infrastructure::hrana::HranaDb;
use genova_core::infrastructure::sql::SqlIdempotency;
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{Fakes, fakes};
use uuid::Uuid;

pub const AT: &str = "2026-12-14T00:00:00Z";

pub fn url() -> String {
    std::env::var("TEST_TURSO_URL").unwrap_or_else(|_| "http://sqld-test:8080".to_string())
}

pub struct ReqwestTransport(reqwest::Client);

#[async_trait(?Send)]
impl HttpTransport for ReqwestTransport {
    async fn post_json(
        &self,
        url: &str,
        bearer: &str,
        body: String,
    ) -> Result<(u16, String), TransportError> {
        let response = self
            .0
            .post(url)
            .bearer_auth(bearer)
            .header("content-type", "application/json")
            .body(body)
            .send()
            .await
            .map_err(|_| TransportError)?;
        let status = response.status().as_u16();
        let text = response.text().await.map_err(|_| TransportError)?;
        Ok((status, text))
    }
}

pub fn db_em(url: &str) -> Rc<dyn DbPort> {
    Rc::new(HranaDb::new(
        ReqwestTransport(reqwest::Client::new()),
        url,
        "local-dev-token",
    ))
}

pub fn db() -> Rc<dyn DbPort> {
    db_em(&url())
}

struct OsRandom;

impl RandomPort for OsRandom {
    fn bytes(&self, len: usize) -> Vec<u8> {
        let mut out = vec![0; len];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut out))
            .expect("/dev/urandom");
        out
    }
}

/// Executa o runner de migrations contra o banco de teste.
pub fn migrate(dir: Option<&str>) -> Output {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut command = Command::new("node");
    command
        .arg(format!("{root}/scripts/migrate.mjs"))
        .env("TURSO_URL", url());
    if let Some(dir) = dir {
        command.env("MIGRATIONS_DIR", dir);
    }
    command.output().expect("node disponivel na imagem tools")
}

pub fn migrated() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let out = migrate(None);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    });
}

/// Igreja isolada de um teste, com um Admin fictício.
pub struct Igreja {
    pub church_id: Uuid,
    pub admin: Uuid,
    pub state: AppState,
    pub fakes: Fakes,
}

impl Igreja {
    pub async fn nova() -> Self {
        migrated();
        let fakes = fakes();
        let mut state = fakes.state.clone();
        let db = db();
        let random: Rc<dyn RandomPort> = Rc::new(OsRandom);
        let ids = UuidV7Gen {
            clock: fakes.clock.clone(),
            random: random.clone(),
        };
        let church_id = ids.uuid_v7();
        state.config.church_id = church_id;
        state.db = db.clone();
        state.ids = Rc::new(ids);
        state.random = random;
        state.idempotency = Rc::new(SqlIdempotency {
            db,
            clock: fakes.clock.clone(),
        });
        let mut igreja = Self {
            church_id,
            admin: Uuid::nil(),
            state,
            fakes,
        };
        igreja.admin = igreja.membro("Admin", None).await;
        igreja
    }

    pub fn id(&self) -> Uuid {
        self.state.ids.uuid_v7()
    }

    pub async fn exec(&self, stmt: Stmt) {
        self.state.db.query(stmt).await.expect("sql");
    }

    pub async fn membro(&self, perfil: &str, cpf: Option<&str>) -> Uuid {
        let id = self.id();
        self.exec(stmt_membro(id, self.church_id, perfil, cpf))
            .await;
        id
    }

    /// Contagem de linhas da igreja numa tabela.
    pub async fn contar(&self, tabela: &str) -> i64 {
        let sql = format!("SELECT COUNT(*) AS n FROM {tabela} WHERE church_id = ?");
        let result = self
            .state
            .db
            .query(Stmt::new(sql).bind(self.church_id))
            .await
            .expect("count");
        result.rows[0].int("n").expect("n")
    }

    pub async fn enviar(&self, req: HttpRequest) -> HttpResponse {
        App::new(self.state.clone()).handle(req).await
    }

    /// Requisição autenticada como o Admin da igreja.
    pub fn como_admin(&self, method: Method, path: &str) -> HttpRequest {
        HttpRequest::new(method, path).header_value("x-dev-user-id", &self.admin.to_string())
    }

    /// Desliga o `dev-auth`: somente o cookie de sessão autentica.
    pub fn sem_dev_auth(&mut self) -> Option<DevAuthConfig> {
        self.state.config.dev_auth.take()
    }
}

pub fn stmt_membro(id: Uuid, church_id: Uuid, perfil: &str, cpf: Option<&str>) -> Stmt {
    Stmt::new(
        "INSERT INTO membros (id, church_id, nome_completo, nome_exibicao, cpf, email, perfil, \
         consentimento_lgpd_versao, consentimento_lgpd_em, created_at, updated_at) \
         VALUES (?, ?, 'Pessoa Exemplo', 'Exemplo', ?, 'pessoa@example.com', ?, '1.0', ?, ?, ?)",
    )
    .bind(id)
    .bind(church_id)
    .bind(cpf)
    .bind(perfil)
    .bind(AT)
    .bind(AT)
    .bind(AT)
}

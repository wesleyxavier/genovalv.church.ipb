//! Fakes compartilhados pelos testes de todas as fases.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};

use crate::application::ids::UuidV7Gen;
use crate::application::ports::*;
use crate::application::{AppConfig, AppState, DevAuthConfig};
use crate::domain::shared::{DEFAULT_CHURCH_ID, parse_utc};
use crate::infrastructure::sql::SqlIdempotency;
use crate::infrastructure::storage::LocalDiskStorageAdapter;

/// Instante inicial dos testes.
pub const AGORA: &str = "2026-12-14T12:00:00Z";

/// Monta uma linha de resultado.
pub fn row(cols: &[(&str, DbValue)]) -> Row {
    let names: Rc<[String]> = cols.iter().map(|(n, _)| (*n).to_string()).collect();
    Row::new(names, cols.iter().map(|(_, v)| v.clone()).collect())
}

pub fn rows(rows: Vec<Row>) -> QueryResult {
    QueryResult {
        rows,
        rows_affected: 0,
    }
}

pub fn affected(rows_affected: u64) -> QueryResult {
    QueryResult {
        rows: Vec::new(),
        rows_affected,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    Query,
    Batch,
    Transaction,
}

#[derive(Debug, Clone)]
pub struct DbCall {
    pub kind: CallKind,
    pub stmts: Vec<Stmt>,
}

type Scripted = Result<Vec<QueryResult>, DbError>;

/// Banco roteirizado: cada chamada consome a próxima resposta da fila.
/// Sem resposta enfileirada, devolve resultados vazios.
#[derive(Default)]
pub struct FakeDb {
    respostas: RefCell<VecDeque<Scripted>>,
    pub calls: RefCell<Vec<DbCall>>,
}

impl FakeDb {
    pub fn push(&self, results: Vec<QueryResult>) {
        self.respostas.borrow_mut().push_back(Ok(results));
    }

    pub fn push_rows(&self, linhas: Vec<Row>) {
        self.push(vec![rows(linhas)]);
    }

    pub fn push_err(&self, err: DbError) {
        self.respostas.borrow_mut().push_back(Err(err));
    }

    pub fn sql(&self) -> Vec<String> {
        self.calls
            .borrow()
            .iter()
            .flat_map(|c| c.stmts.iter().map(|s| s.sql.clone()))
            .collect()
    }

    fn call(&self, kind: CallKind, stmts: Vec<Stmt>) -> Scripted {
        let len = stmts.len();
        self.calls.borrow_mut().push(DbCall { kind, stmts });
        let mut results = self
            .respostas
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| Ok(Vec::new()))?;
        results.resize_with(len, QueryResult::default);
        Ok(results)
    }
}

#[async_trait(?Send)]
impl DbPort for FakeDb {
    async fn query(&self, stmt: Stmt) -> Result<QueryResult, DbError> {
        Ok(self.call(CallKind::Query, vec![stmt])?.remove(0))
    }

    async fn batch(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError> {
        self.call(CallKind::Batch, stmts)
    }

    async fn transaction(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError> {
        self.call(CallKind::Transaction, stmts)
    }
}

pub struct FixedClock(Cell<DateTime<Utc>>);

impl Default for FixedClock {
    fn default() -> Self {
        Self(Cell::new(parse_utc(AGORA).unwrap_or_default()))
    }
}

impl FixedClock {
    pub fn advance(&self, duration: Duration) {
        self.0.set(self.0.get() + duration);
    }
}

impl ClockPort for FixedClock {
    fn now_utc(&self) -> DateTime<Utc> {
        self.0.get()
    }
}

/// Bytes previsíveis: o n-ésimo pedido devolve o byte `n` repetido.
#[derive(Default)]
pub struct FakeRandom(Cell<u8>);

impl RandomPort for FakeRandom {
    fn bytes(&self, len: usize) -> Vec<u8> {
        self.0.set(self.0.get().wrapping_add(1));
        vec![self.0.get(); len]
    }
}

/// Identificadores v7 determinísticos.
pub fn seq_ids() -> UuidV7Gen {
    UuidV7Gen {
        clock: Rc::new(FixedClock::default()),
        random: Rc::new(FakeRandom::default()),
    }
}

#[derive(Default)]
pub struct MemoryLogger(pub RefCell<Vec<LogEvent>>);

impl TelemetryLogger for MemoryLogger {
    fn log(&self, event: &LogEvent) {
        self.0.borrow_mut().push(event.clone());
    }
}

/// Objetos em memória.
#[derive(Default)]
pub struct FakeStorage {
    pub objetos: RefCell<BTreeMap<String, StoredObject>>,
    pub indisponivel: Cell<bool>,
}

impl FakeStorage {
    fn disponivel(&self) -> Result<(), StorageError> {
        if self.indisponivel.get() {
            Err(StorageError::Unavailable)
        } else {
            Ok(())
        }
    }
}

#[async_trait(?Send)]
impl ObjectStorePort for FakeStorage {
    async fn put(&self, key: &str, content_type: &str, bytes: Vec<u8>) -> Result<(), StorageError> {
        self.disponivel()?;
        let meta = ObjectMeta {
            key: key.to_string(),
            size: bytes.len() as u64,
            content_type: content_type.to_string(),
            uploaded_at: parse_utc(AGORA).unwrap_or_default(),
        };
        self.objetos
            .borrow_mut()
            .insert(key.to_string(), StoredObject { meta, bytes });
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Option<StoredObject>, StorageError> {
        self.disponivel()?;
        Ok(self.objetos.borrow().get(key).cloned())
    }

    async fn head(&self, key: &str) -> Result<Option<ObjectMeta>, StorageError> {
        Ok(self.get(key).await?.map(|o| o.meta))
    }

    async fn list(&self, prefix: &str) -> Result<Vec<ObjectMeta>, StorageError> {
        self.disponivel()?;
        let objetos = self.objetos.borrow();
        Ok(objetos
            .values()
            .filter(|o| o.meta.key.starts_with(prefix))
            .map(|o| o.meta.clone())
            .collect())
    }

    async fn delete(&self, key: &str) -> Result<(), StorageError> {
        self.disponivel()?;
        self.objetos.borrow_mut().remove(key);
        Ok(())
    }
}

#[derive(Default)]
pub struct FakeMailer {
    /// `(email, token)` enviados.
    pub enviados: RefCell<Vec<(String, String)>>,
    pub falhar: Cell<bool>,
}

#[async_trait(?Send)]
impl MailerPort for FakeMailer {
    async fn enviar_convite(&self, email: &str, token: &str) -> Result<(), ProviderError> {
        if self.falhar.get() {
            return Err(ProviderError);
        }
        self.enviados
            .borrow_mut()
            .push((email.to_string(), token.to_string()));
        Ok(())
    }
}

/// Aceita somente tokens no formato `fake:<sub>`.
#[derive(Default)]
pub struct FakeIdentityProvider;

#[async_trait(?Send)]
impl IdentityProviderPort for FakeIdentityProvider {
    async fn validar_token(&self, token: &str) -> Result<String, ProviderError> {
        token
            .strip_prefix("fake:")
            .map(str::to_string)
            .ok_or(ProviderError)
    }
}

type RespostaHttp = Result<(u16, String), TransportError>;

/// Transporte Hrana roteirizado.
#[derive(Default, Clone)]
pub struct FakeTransport {
    pub respostas: Rc<RefCell<VecDeque<RespostaHttp>>>,
    /// `(url, bearer, corpo)` de cada envio.
    pub enviados: Rc<RefCell<Vec<(String, String, String)>>>,
}

#[async_trait(?Send)]
impl HttpTransport for FakeTransport {
    async fn post_json(
        &self,
        url: &str,
        bearer: &str,
        body: String,
    ) -> Result<(u16, String), TransportError> {
        self.enviados
            .borrow_mut()
            .push((url.to_string(), bearer.to_string(), body));
        self.respostas
            .borrow_mut()
            .pop_front()
            .unwrap_or(Err(TransportError))
    }
}

/// `AppState` montado com fakes, com acesso a cada um deles.
pub struct Fakes {
    pub db: Rc<FakeDb>,
    pub clock: Rc<FixedClock>,
    pub logger: Rc<MemoryLogger>,
    pub storage: Rc<FakeStorage>,
    pub state: AppState,
}

/// Ambiente `dev` com `dev-auth` sem usuário padrão e storage local.
pub fn fakes() -> Fakes {
    let db = Rc::new(FakeDb::default());
    let clock = Rc::new(FixedClock::default());
    let random = Rc::new(FakeRandom::default());
    let logger = Rc::new(MemoryLogger::default());
    let storage = Rc::new(FakeStorage::default());
    let local = Rc::new(LocalDiskStorageAdapter {
        store: storage.clone(),
        clock: clock.clone(),
        secret: b"segredo-de-teste".to_vec(),
    });
    let state = AppState {
        config: AppConfig {
            app_env: "dev".to_string(),
            church_id: DEFAULT_CHURCH_ID,
            dev_auth: Some(DevAuthConfig::default()),
        },
        db: db.clone(),
        clock: clock.clone(),
        ids: Rc::new(UuidV7Gen {
            clock: clock.clone(),
            random: random.clone(),
        }),
        random,
        logger: logger.clone(),
        idempotency: Rc::new(SqlIdempotency {
            db: db.clone(),
            clock: clock.clone(),
        }),
        storage: local.clone(),
        local_storage: Some(local),
        mailer: None,
    };
    Fakes {
        db,
        clock,
        logger,
        storage,
        state,
    }
}

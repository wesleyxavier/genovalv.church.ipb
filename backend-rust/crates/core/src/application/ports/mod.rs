//! Fronteiras do núcleo. Implementações reais ficam em `infrastructure` e no crate worker.

mod db;
mod idempotency;
mod platform;
mod storage;

pub use db::{DbError, DbPort, DbValue, QueryResult, Row, Stmt};
pub use idempotency::{IdempotencyOutcome, IdempotencyPort};
pub use platform::{
    ClockPort, HttpTransport, IdPort, IdentityProviderPort, LogEvent, LogLevel, MailerPort,
    ProviderError, RandomPort, TelemetryLogger, TransportError,
};
pub use storage::{
    FileStoragePort, ObjectMeta, ObjectStorePort, PresignedUrl, StorageError, StoredObject,
};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

pub trait ClockPort {
    fn now_utc(&self) -> DateTime<Utc>;
}

pub trait IdPort {
    fn uuid_v7(&self) -> Uuid;
}

pub trait RandomPort {
    /// Bytes criptograficamente seguros.
    fn bytes(&self, len: usize) -> Vec<u8>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

/// Não há campo de texto livre: somente IDs, códigos, rota padrão, status e duração.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LogEvent {
    pub level: LogLevel,
    pub trace_id: String,
    pub user_id: Option<Uuid>,
    pub code: Option<&'static str>,
    pub route_pattern: &'static str,
    pub status: u16,
    pub duration_ms: i64,
}

impl LogEvent {
    pub fn to_json(&self) -> String {
        serde_json::json!(self).to_string()
    }
}

pub trait TelemetryLogger {
    fn log(&self, event: &LogEvent);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransportError;

/// POST JSON usado pelo cliente Hrana. Retorna status e corpo.
#[async_trait(?Send)]
pub trait HttpTransport {
    async fn post_json(
        &self,
        url: &str,
        bearer: &str,
        body: String,
    ) -> Result<(u16, String), TransportError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderError;

/// Fase 7 (Auth0). No MVP existe somente o fake.
#[async_trait(?Send)]
pub trait IdentityProviderPort {
    /// Valida o token externo e devolve o `sub`.
    async fn validar_token(&self, token: &str) -> Result<String, ProviderError>;
}

/// Fase 7 (SMTP). No MVP existe somente o fake.
#[async_trait(?Send)]
pub trait MailerPort {
    async fn enviar_convite(&self, email: &str, token: &str) -> Result<(), ProviderError>;
}

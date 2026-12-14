//! `WorkersLogsLogger`: uma linha JSON por evento, sem PII.

use genova_core::application::ports::{LogEvent, TelemetryLogger};
use genova_core::application::rotina::ResumoRotina;
use genova_core::domain::shared::AppError;
use worker::console_log;

pub struct WorkersLogsLogger;

impl TelemetryLogger for WorkersLogsLogger {
    fn log(&self, event: &LogEvent) {
        console_log!("{}", event.to_json());
    }
}

/// Resultado do Cron: somente contagens e códigos.
pub fn rotina(resultado: Result<ResumoRotina, AppError>) {
    let linha = match resultado {
        Ok(r) => serde_json::json!({
            "level": "info", "route_pattern": "scheduled",
            "idempotency_keys": r.idempotency_keys, "sessoes": r.sessoes,
            "membros": r.membros, "arquivos": r.arquivos,
        }),
        Err(e) => {
            serde_json::json!({ "level": "error", "route_pattern": "scheduled", "code": e.code })
        }
    };
    console_log!("{linha}");
}

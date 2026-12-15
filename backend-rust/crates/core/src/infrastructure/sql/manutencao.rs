use uuid::Uuid;

use crate::application::ports::Stmt;

/// `idempotency_keys` não tem `church_id`: a limpeza por validade é global.
pub fn apagar_idempotencia_expirada(agora: &str) -> Stmt {
    Stmt::new("DELETE FROM idempotency_keys WHERE expires_at <= ?").bind(agora)
}

pub fn apagar_sessoes_vencidas(church_id: Uuid, agora: &str) -> Stmt {
    Stmt::new("DELETE FROM sessoes WHERE church_id = ? AND device_expires_at <= ?")
        .bind(church_id)
        .bind(agora)
}

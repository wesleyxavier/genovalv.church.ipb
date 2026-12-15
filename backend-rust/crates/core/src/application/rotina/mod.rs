//! Rotina diária do Cron Trigger.

use super::AppState;
use crate::domain::shared::{AppError, fmt_utc};
use crate::infrastructure::sql::manutencao as sql;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ResumoRotina {
    pub idempotency_keys: u64,
    pub sessoes: u64,
    /// Fase 2: ex-membros anonimizados por retenção.
    pub membros: u64,
    /// Comprovantes e imagens de comunicado órfãos removidos.
    pub arquivos: u64,
}

/// Sessões só saem após `device_expires_at`: antes disso a chave offline ainda é recuperável.
pub async fn executar(state: &AppState) -> Result<ResumoRotina, AppError> {
    let agora = fmt_utc(state.clock.now_utc());
    let church_id = state.config.church_id;
    let results = state
        .db
        .batch(vec![
            sql::apagar_idempotencia_expirada(&agora),
            sql::apagar_sessoes_vencidas(church_id, &agora),
        ])
        .await?;
    let afetadas = |i: usize| results.get(i).map_or(0, |r| r.rows_affected);
    Ok(ResumoRotina {
        idempotency_keys: afetadas(0),
        sessoes: afetadas(1),
        membros: super::membros::rotina_diaria(state).await?,
        arquivos: super::financeiro::rotina_diaria(state).await?
            + super::comunicados::rotina_diaria(state).await?,
    })
}

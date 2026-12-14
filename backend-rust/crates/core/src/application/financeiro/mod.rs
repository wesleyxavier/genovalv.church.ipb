//! Casos de uso do financeiro (Fase 5).

use super::AppState;
use crate::domain::shared::AppError;

/// Fase 5: limpeza de comprovantes órfãos (task 5.4).
pub async fn rotina_diaria(_state: &AppState) -> Result<u64, AppError> {
    Ok(0)
}

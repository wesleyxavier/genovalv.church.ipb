//! Repositórios SQL sobre `DbPort`. Toda query de domínio filtra por `church_id`.

pub mod administracao;
pub mod auditoria;
pub mod auth;
pub mod celulas;
pub mod comunicados;
pub mod ebd;
pub mod escalas;
pub mod eventos;
pub mod financeiro;
mod idempotency;
pub mod importacao;
pub mod manutencao;
pub mod membros;
pub mod painel;
pub mod perfil;

pub use idempotency::SqlIdempotency;

use crate::application::ports::{DbError, QueryResult, Row};
use crate::domain::shared::AppError;

/// Resultado do batch `[página, contagem]`: itens lidos e total (`total`).
fn pagina_e_total<T>(
    results: Vec<QueryResult>,
    ler: fn(&Row) -> Result<T, DbError>,
) -> Result<(Vec<T>, i64), AppError> {
    let mut results = results.into_iter();
    let linhas = results.next().unwrap_or_default().rows;
    let contagem = results.next().unwrap_or_default().rows;
    let items = linhas.iter().map(ler).collect::<Result<Vec<_>, _>>()?;
    let total = match contagem.first() {
        Some(row) => row.int("total")?,
        None => 0,
    };
    Ok((items, total))
}

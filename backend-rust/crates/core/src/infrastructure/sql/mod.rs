//! Repositórios SQL sobre `DbPort`. Toda query de domínio filtra por `church_id`.

pub mod auditoria;
pub mod auth;
pub mod celulas;
pub mod ebd;
pub mod escalas;
pub mod financeiro;
mod idempotency;
pub mod importacao;
pub mod manutencao;
pub mod membros;
pub mod perfil;

pub use idempotency::SqlIdempotency;

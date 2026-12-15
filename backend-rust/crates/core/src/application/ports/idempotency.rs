use async_trait::async_trait;

use super::DbError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdempotencyOutcome {
    /// Chave reservada para esta requisição: execute o handler.
    Nova,
    /// Mesma requisição já concluída: devolva a resposta salva.
    Repetida {
        status: u16,
        body: String,
    },
    EmAndamento,
    /// Mesma chave com outro corpo, rota ou usuário.
    Reutilizada,
}

#[async_trait(?Send)]
pub trait IdempotencyPort {
    async fn claim(
        &self,
        key: &str,
        user_id: &str,
        request_hash: &str,
    ) -> Result<IdempotencyOutcome, DbError>;
    async fn complete(
        &self,
        key: &str,
        user_id: &str,
        status: u16,
        body: &str,
    ) -> Result<(), DbError>;
    async fn release(&self, key: &str, user_id: &str) -> Result<(), DbError>;
}

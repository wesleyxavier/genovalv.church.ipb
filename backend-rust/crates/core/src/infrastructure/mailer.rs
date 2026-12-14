//! E-mail simulado, somente para desenvolvimento. SMTP real é da Fase 7.

use async_trait::async_trait;

use crate::application::ports::{MailerPort, ProviderError};

/// Não envia nem registra nada: e-mail e token nunca vão para o log.
pub struct SimulatedMailer;

#[async_trait(?Send)]
impl MailerPort for SimulatedMailer {
    async fn enviar_convite(&self, _email: &str, _token: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

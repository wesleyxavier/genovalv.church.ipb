use std::rc::Rc;

use uuid::Uuid;

use super::ports::{
    ClockPort, DbPort, FileStoragePort, IdPort, IdempotencyPort, MailerPort, RandomPort,
    TelemetryLogger,
};
use crate::infrastructure::storage::LocalDiskStorageAdapter;

/// Presente somente quando o build tem a feature `dev-auth`.
#[derive(Debug, Clone, Default)]
pub struct DevAuthConfig {
    pub user_id: Option<String>,
    pub perfil: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub church_id: Uuid,
    pub dev_auth: Option<DevAuthConfig>,
}

/// Ports da aplicação. Handlers instanciam repositórios e use cases a partir daqui.
#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: Rc<dyn DbPort>,
    pub clock: Rc<dyn ClockPort>,
    pub ids: Rc<dyn IdPort>,
    pub random: Rc<dyn RandomPort>,
    pub logger: Rc<dyn TelemetryLogger>,
    pub idempotency: Rc<dyn IdempotencyPort>,
    pub storage: Rc<dyn FileStoragePort>,
    /// Presente quando o storage é o simulado local; habilita `/api/_local-storage`.
    pub local_storage: Option<Rc<LocalDiskStorageAdapter>>,
    /// `None` sem `prod-cloud`: convites respondem 501.
    pub mailer: Option<Rc<dyn MailerPort>>,
}

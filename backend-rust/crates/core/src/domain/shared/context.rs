use uuid::Uuid;

use crate::domain::rbac::Perfil;

/// Igreja única do MVP (PRD D1).
pub const DEFAULT_CHURCH_ID: Uuid = Uuid::from_u128(0x0193_0000_0000_7000_8000_0000_0000_0001);

/// Criado somente pelos guards. `church_id` nunca vem do cliente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestContext {
    pub church_id: Uuid,
    pub user_id: Uuid,
    pub perfil: Perfil,
    pub trace_id: String,
}

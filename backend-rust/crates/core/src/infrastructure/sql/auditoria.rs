//! `auditoria_acoes`: quem fez o quê em qual entidade, sem dado pessoal.

use uuid::Uuid;

use crate::application::ports::Stmt;

#[derive(Debug, Clone, Copy)]
pub struct AcaoAuditada<'a> {
    pub id: Uuid,
    pub church_id: Uuid,
    pub ator: Uuid,
    /// Ex.: `perfil.editar`.
    pub acao: &'a str,
    pub entidade: &'a str,
    pub entidade_id: Uuid,
    pub em: &'a str,
}

pub fn registrar(a: AcaoAuditada<'_>) -> Stmt {
    Stmt::new(
        "INSERT INTO auditoria_acoes (id, church_id, actor_user_id, acao, entidade, entidade_id, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(a.id)
    .bind(a.church_id)
    .bind(a.ator)
    .bind(a.acao)
    .bind(a.entidade)
    .bind(a.entidade_id)
    .bind(a.em)
}

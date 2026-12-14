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

/// Para a transação em que a escrita anterior é condicional: só registra se ela gravou.
pub fn registrar_se_alterou(a: AcaoAuditada<'_>) -> Stmt {
    let mut stmt = registrar(a);
    stmt.sql = stmt.sql.replace(
        "VALUES (?, ?, ?, ?, ?, ?, ?)",
        "SELECT ?, ?, ?, ?, ?, ?, ? WHERE changes() = 1",
    );
    stmt
}

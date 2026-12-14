use uuid::Uuid;

use crate::application::ports::Stmt;

pub fn membro_ativo(church_id: Uuid, id: Uuid) -> Stmt {
    Stmt::new("SELECT perfil, nome_exibicao, email FROM membros WHERE id = ? AND church_id = ? AND ativo = 1")
        .bind(id)
        .bind(church_id)
}

/// Um membro ativo por perfil (o de menor `id`, ou seja, o do seed) para a tela de acesso
/// de desenvolvimento.
pub fn usuarios_dev(church_id: Uuid) -> Stmt {
    Stmt::new(
        "SELECT id, nome_exibicao, perfil FROM membros WHERE id IN \
         (SELECT MIN(id) FROM membros WHERE church_id = ? AND ativo = 1 GROUP BY perfil) \
         ORDER BY perfil",
    )
    .bind(church_id)
}

pub fn sessao_valida(church_id: Uuid, id: &str, agora: &str) -> Stmt {
    Stmt::new(
        "SELECT s.user_id, s.expires_at, s.device_expires_at, m.perfil FROM sessoes s \
         JOIN membros m ON m.id = s.user_id AND m.church_id = s.church_id \
         WHERE s.id = ? AND s.church_id = ? AND s.expires_at > ? AND m.ativo = 1",
    )
    .bind(id)
    .bind(church_id)
    .bind(agora)
}

pub fn renovar_sessao(church_id: Uuid, id: &str, expires_at: &str) -> Stmt {
    Stmt::new("UPDATE sessoes SET expires_at = ? WHERE id = ? AND church_id = ?")
        .bind(expires_at)
        .bind(id)
        .bind(church_id)
}

pub fn sessao_do_usuario(church_id: Uuid, user_id: Uuid, id: &str, agora: &str) -> Stmt {
    Stmt::new(
        "SELECT s.indexeddb_key_b64, s.expires_at, s.device_expires_at, m.nome_exibicao FROM sessoes s \
         JOIN membros m ON m.id = s.user_id AND m.church_id = s.church_id \
         WHERE s.id = ? AND s.church_id = ? AND s.user_id = ? AND s.expires_at > ?",
    )
    .bind(id)
    .bind(church_id)
    .bind(user_id)
    .bind(agora)
}

pub struct NovaSessao<'a> {
    pub id: &'a str,
    pub church_id: Uuid,
    pub user_id: Uuid,
    pub chave_nova: &'a str,
    /// Hash do cookie anterior; a chave dele tem preferência.
    pub sessao_anterior: &'a str,
    pub device_expires_at: &'a str,
    pub expires_at: &'a str,
    pub agora: &'a str,
}

/// Preserva a chave offline de uma sessão ainda dentro do limite do aparelho (design D8).
pub fn criar_sessao(s: NovaSessao<'_>) -> Stmt {
    Stmt::new(
        "INSERT INTO sessoes (id, church_id, user_id, indexeddb_key_b64, device_expires_at, expires_at, created_at) \
         VALUES (?, ?, ?, COALESCE((SELECT indexeddb_key_b64 FROM sessoes \
           WHERE church_id = ? AND user_id = ? AND device_expires_at > ? \
           ORDER BY (id = ?) DESC, created_at DESC LIMIT 1), ?), ?, ?, ?)",
    )
    .bind(s.id)
    .bind(s.church_id)
    .bind(s.user_id)
    .bind(s.church_id)
    .bind(s.user_id)
    .bind(s.agora)
    .bind(s.sessao_anterior)
    .bind(s.chave_nova)
    .bind(s.device_expires_at)
    .bind(s.expires_at)
    .bind(s.agora)
}

pub fn limpar_sessoes_expiradas(church_id: Uuid, user_id: Uuid, agora: &str) -> Stmt {
    Stmt::new("DELETE FROM sessoes WHERE church_id = ? AND user_id = ? AND expires_at <= ?")
        .bind(church_id)
        .bind(user_id)
        .bind(agora)
}

pub fn apagar_sessao(church_id: Uuid, user_id: Uuid, id: &str) -> Stmt {
    Stmt::new("DELETE FROM sessoes WHERE id = ? AND church_id = ? AND user_id = ?")
        .bind(id)
        .bind(church_id)
        .bind(user_id)
}

pub fn criar_convite(
    church_id: Uuid,
    token_hash: &str,
    membro_id: Uuid,
    email: &str,
    expires_at: &str,
    agora: &str,
) -> Stmt {
    Stmt::new(
        "INSERT INTO convites_acesso (token_hash, church_id, membro_id, email_destino, expires_at, created_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(token_hash)
    .bind(church_id)
    .bind(membro_id)
    .bind(email)
    .bind(expires_at)
    .bind(agora)
}

pub fn usar_convite(church_id: Uuid, token_hash: &str, agora: &str) -> Stmt {
    Stmt::new(
        "UPDATE convites_acesso SET usado_em = ? \
         WHERE token_hash = ? AND church_id = ? AND usado_em IS NULL AND expires_at > ?",
    )
    .bind(agora)
    .bind(token_hash)
    .bind(church_id)
    .bind(agora)
}

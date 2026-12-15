use uuid::Uuid;

use crate::application::ports::Stmt;

/// Acesso bloqueado pelo Admin: a pessoa não entra, não usa convite nem sessão.
fn sem_bloqueio(membro: &str) -> String {
    format!(
        "NOT EXISTS (SELECT 1 FROM membros_extra x WHERE x.membro_id = {membro} \
         AND x.bloqueado_em IS NOT NULL)"
    )
}

pub fn membro_ativo(church_id: Uuid, id: Uuid) -> Stmt {
    Stmt::new(format!(
        "SELECT perfil, nome_exibicao, email FROM membros WHERE id = ? AND church_id = ? AND ativo = 1 \
         AND {}",
        sem_bloqueio("membros.id")
    ))
        .bind(id)
        .bind(church_id)
}

/// Um membro ativo por perfil (o de menor `id`, ou seja, o do seed) para a tela de acesso
/// de desenvolvimento.
pub fn usuarios_dev(church_id: Uuid) -> Stmt {
    Stmt::new(format!(
        "SELECT id, nome_exibicao, perfil FROM membros WHERE id IN \
         (SELECT MIN(id) FROM membros WHERE church_id = ? AND ativo = 1 AND {} GROUP BY perfil) \
         ORDER BY perfil",
        sem_bloqueio("membros.id")
    ))
    .bind(church_id)
}

pub fn sessao_valida(church_id: Uuid, id: &str, agora: &str) -> Stmt {
    Stmt::new(format!(
        "SELECT s.user_id, s.expires_at, s.device_expires_at, m.perfil FROM sessoes s \
         JOIN membros m ON m.id = s.user_id AND m.church_id = s.church_id \
         WHERE s.id = ? AND s.church_id = ? AND s.expires_at > ? AND m.ativo = 1 AND {}",
        sem_bloqueio("m.id")
    ))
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
    Stmt::new(format!(
        "UPDATE convites_acesso SET usado_em = ? \
         WHERE token_hash = ? AND church_id = ? AND usado_em IS NULL AND expires_at > ? \
         AND EXISTS (SELECT 1 FROM membros m WHERE m.id = convites_acesso.membro_id \
           AND m.church_id = convites_acesso.church_id AND m.ativo = 1 AND {})",
        sem_bloqueio("m.id")
    ))
    .bind(agora)
    .bind(token_hash)
    .bind(church_id)
    .bind(agora)
}

/// Link pedido pela própria pessoa: só grava para membro ativo com o e-mail e sem pedido recente.
pub fn criar_link(
    church_id: Uuid,
    token_hash: &str,
    email: &str,
    expires_at: &str,
    agora: &str,
    recente_desde: &str,
) -> Stmt {
    Stmt::new(format!(
        "INSERT INTO convites_acesso (token_hash, church_id, membro_id, email_destino, expires_at, created_at) \
         SELECT ?, m.church_id, m.id, m.email, ?, ? FROM membros m \
         WHERE m.church_id = ? AND m.email = ? AND m.ativo = 1 AND {} AND NOT EXISTS \
           (SELECT 1 FROM convites_acesso c WHERE c.church_id = m.church_id AND c.membro_id = m.id \
            AND c.usado_em IS NULL AND c.created_at > ?) \
         ORDER BY m.id LIMIT 1",
        sem_bloqueio("m.id")
    ))
    .bind(token_hash)
    .bind(expires_at)
    .bind(agora)
    .bind(church_id)
    .bind(email)
    .bind(recente_desde)
}

pub struct SessaoDoConvite<'a> {
    pub id: &'a str,
    pub church_id: Uuid,
    pub token_hash: &'a str,
    pub chave_nova: &'a str,
    pub device_expires_at: &'a str,
    pub expires_at: &'a str,
    pub agora: &'a str,
}

/// Executar logo após [`usar_convite`]: `changes() = 1` garante que só o primeiro uso cria sessão.
/// Preserva a chave offline de uma sessão ainda dentro do limite do aparelho.
pub fn criar_sessao_do_convite(s: SessaoDoConvite<'_>) -> Stmt {
    Stmt::new(
        "INSERT INTO sessoes (id, church_id, user_id, indexeddb_key_b64, device_expires_at, expires_at, created_at) \
         SELECT ?, c.church_id, c.membro_id, COALESCE((SELECT a.indexeddb_key_b64 FROM sessoes a \
           WHERE a.church_id = c.church_id AND a.user_id = c.membro_id AND a.device_expires_at > ? \
           ORDER BY a.created_at DESC LIMIT 1), ?), ?, ?, ? FROM convites_acesso c \
         WHERE c.token_hash = ? AND c.church_id = ? AND changes() = 1",
    )
    .bind(s.id)
    .bind(s.agora)
    .bind(s.chave_nova)
    .bind(s.device_expires_at)
    .bind(s.expires_at)
    .bind(s.agora)
    .bind(s.token_hash)
    .bind(s.church_id)
}

pub fn dono_do_convite(church_id: Uuid, token_hash: &str) -> Stmt {
    Stmt::new("SELECT membro_id FROM convites_acesso WHERE token_hash = ? AND church_id = ?")
        .bind(token_hash)
        .bind(church_id)
}

pub fn apagar_sessoes(church_id: Uuid, user_id: Uuid) -> Stmt {
    Stmt::new("DELETE FROM sessoes WHERE church_id = ? AND user_id = ?")
        .bind(church_id)
        .bind(user_id)
}

/// Entrada por convite ou link. Executar na mesma transação, depois de criar a sessão:
/// só registra quando a sessão foi criada.
pub fn registrar_entrada_por_convite(
    id: Uuid,
    church_id: Uuid,
    token_hash: &str,
    agora: &str,
) -> Stmt {
    Stmt::new(
        "INSERT INTO auditoria_acoes (id, church_id, actor_user_id, acao, entidade, entidade_id, created_at) \
         SELECT ?, c.church_id, c.membro_id, 'acesso.entrar', 'membro', c.membro_id, ? FROM convites_acesso c \
         WHERE c.token_hash = ? AND c.church_id = ? AND changes() = 1",
    )
    .bind(id)
    .bind(agora)
    .bind(token_hash)
    .bind(church_id)
}

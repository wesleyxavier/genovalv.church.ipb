//! Usuários, histórico, relatórios e dados da igreja. Toda query filtra por `church_id`.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, Row, Stmt};
use crate::domain::administracao::DadosIgreja;
use crate::domain::shared::AppError;
use crate::infrastructure::sql::membros::NAO_E_ULTIMO_ADMIN;
use crate::infrastructure::sql::pagina_e_total;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Usuario {
    pub id: String,
    pub nome: String,
    pub email: Option<String>,
    pub perfil: String,
    pub bloqueado: bool,
    /// Sessões ainda válidas.
    pub sessoes: i64,
    pub convite_pendente: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FiltroUsuarios {
    pub busca: Option<String>,
    pub perfil: Option<String>,
}

fn ler_usuario(r: &Row) -> Result<Usuario, DbError> {
    Ok(Usuario {
        id: r.text("id")?,
        nome: r.text("nome")?,
        email: r.opt_text("email")?,
        perfil: r.text("perfil")?,
        bloqueado: r.int("bloqueado")? == 1,
        sessoes: r.int("sessoes")?,
        convite_pendente: r.int("convite_pendente")? == 1,
    })
}

const FILTRO: &str = "m.church_id = ? AND m.ativo = 1 AND (? IS NULL OR m.perfil = ?) \
     AND (? IS NULL OR instr(lower(m.nome_completo), lower(?)) > 0 \
       OR instr(lower(COALESCE(m.email, '')), lower(?)) > 0)";

fn filtrado(stmt: Stmt, church_id: Uuid, f: &FiltroUsuarios) -> Stmt {
    stmt.bind(church_id)
        .bind(f.perfil.clone())
        .bind(f.perfil.clone())
        .bind(f.busca.clone())
        .bind(f.busca.clone())
        .bind(f.busca.clone())
}

/// Membros ativos; quem tem perfil diferente de Membro vem primeiro.
pub async fn usuarios(
    db: &dyn DbPort,
    church_id: Uuid,
    filtro: &FiltroUsuarios,
    agora: &str,
    limite: i64,
    offset: i64,
) -> Result<(Vec<Usuario>, i64), AppError> {
    let pagina = Stmt::new(format!(
        "SELECT m.id AS id, m.nome_completo AS nome, m.email AS email, m.perfil AS perfil, \
         EXISTS (SELECT 1 FROM membros_extra x WHERE x.membro_id = m.id AND x.bloqueado_em IS NOT NULL) AS bloqueado, \
         (SELECT COUNT(*) FROM sessoes s WHERE s.church_id = m.church_id AND s.user_id = m.id \
           AND s.expires_at > ?) AS sessoes, \
         EXISTS (SELECT 1 FROM convites_acesso c WHERE c.church_id = m.church_id AND c.membro_id = m.id \
           AND c.usado_em IS NULL AND c.expires_at > ?) AS convite_pendente \
         FROM membros m WHERE {FILTRO} \
         ORDER BY m.perfil = 'Membro', m.nome_completo COLLATE NOCASE, m.id LIMIT ? OFFSET ?"
    ))
    .bind(agora)
    .bind(agora);
    let pagina = filtrado(pagina, church_id, filtro)
        .bind(limite)
        .bind(offset);
    let total = filtrado(
        Stmt::new(format!(
            "SELECT COUNT(*) AS total FROM membros m WHERE {FILTRO}"
        )),
        church_id,
        filtro,
    );
    pagina_e_total(db.batch(vec![pagina, total]).await?, ler_usuario)
}

pub async fn usuario_ativo(db: &dyn DbPort, church_id: Uuid, id: Uuid) -> Result<bool, AppError> {
    let stmt = Stmt::new("SELECT id FROM membros WHERE id = ? AND church_id = ? AND ativo = 1")
        .bind(id)
        .bind(church_id);
    Ok(!db.query(stmt).await?.rows.is_empty())
}

/// `false` quando a mudança deixaria a igreja sem Admin ativo.
pub async fn mudar_perfil(
    db: &dyn DbPort,
    church_id: Uuid,
    id: Uuid,
    perfil: &str,
    agora: &str,
) -> Result<bool, AppError> {
    let stmt = Stmt::new(format!(
        "UPDATE membros SET perfil = ?, updated_at = ? WHERE id = ? AND church_id = ? AND ativo = 1 \
         AND (? = 'Admin' OR {NAO_E_ULTIMO_ADMIN})"
    ))
    .bind(perfil)
    .bind(agora)
    .bind(id)
    .bind(church_id)
    .bind(perfil);
    Ok(db.query(stmt).await?.rows_affected == 1)
}

/// Bloqueia, remove as sessões e invalida os convites na mesma transação.
/// `false` quando o alvo é o último Admin ativo.
pub async fn bloquear(
    db: &dyn DbPort,
    church_id: Uuid,
    id: Uuid,
    agora: &str,
) -> Result<bool, AppError> {
    let bloqueio = Stmt::new(format!(
        "INSERT INTO membros_extra (membro_id, church_id, bloqueado_em) \
         SELECT id, church_id, ? FROM membros WHERE id = ? AND church_id = ? AND {NAO_E_ULTIMO_ADMIN} \
         ON CONFLICT(membro_id) DO UPDATE SET bloqueado_em = excluded.bloqueado_em"
    ))
    .bind(agora)
    .bind(id)
    .bind(church_id);
    let mut stmts = vec![bloqueio];
    for (tabela, coluna) in [("sessoes", "user_id"), ("convites_acesso", "membro_id")] {
        stmts.push(
            Stmt::new(format!(
                "DELETE FROM {tabela} WHERE church_id = ? AND {coluna} = ? AND EXISTS \
                 (SELECT 1 FROM membros_extra x WHERE x.membro_id = ? AND x.bloqueado_em IS NOT NULL)"
            ))
            .bind(church_id)
            .bind(id)
            .bind(id),
        );
    }
    let results = db.transaction(stmts).await?;
    Ok(results.first().is_some_and(|r| r.rows_affected == 1))
}

pub async fn desbloquear(db: &dyn DbPort, church_id: Uuid, id: Uuid) -> Result<(), AppError> {
    let stmt = Stmt::new(
        "UPDATE membros_extra SET bloqueado_em = NULL WHERE membro_id = ? AND church_id = ?",
    )
    .bind(id)
    .bind(church_id);
    db.query(stmt).await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Registro {
    pub id: String,
    pub usuario: String,
    pub acao: String,
    pub entidade: String,
    pub em: String,
}

fn ler_registro(r: &Row) -> Result<Registro, DbError> {
    Ok(Registro {
        id: r.text("id")?,
        usuario: r.text("usuario")?,
        acao: r.text("acao")?,
        entidade: r.text("entidade")?,
        em: r.text("em")?,
    })
}

const PERIODO: &str =
    "a.church_id = ? AND a.created_at >= ? AND (? IS NULL OR a.actor_user_id = ?)";

/// Mais recentes primeiro, a partir de `desde` e, se informado, de um autor.
pub async fn historico(
    db: &dyn DbPort,
    church_id: Uuid,
    desde: &str,
    autor: Option<Uuid>,
    limite: i64,
    offset: i64,
) -> Result<(Vec<Registro>, i64), AppError> {
    let autor = autor.map(|a| a.to_string());
    let filtrar = |sql: String| {
        Stmt::new(sql)
            .bind(church_id)
            .bind(desde)
            .bind(autor.clone())
            .bind(autor.clone())
    };
    let pagina = filtrar(format!(
        "SELECT a.id AS id, m.nome_completo AS usuario, a.acao AS acao, a.entidade AS entidade, \
         a.created_at AS em FROM auditoria_acoes a \
         JOIN membros m ON m.id = a.actor_user_id AND m.church_id = a.church_id \
         WHERE {PERIODO} ORDER BY a.created_at DESC, a.id DESC LIMIT ? OFFSET ?"
    ))
    .bind(limite)
    .bind(offset);
    let total = filtrar(format!(
        "SELECT COUNT(*) AS total FROM auditoria_acoes a WHERE {PERIODO}"
    ));
    pagina_e_total(db.batch(vec![pagina, total]).await?, ler_registro)
}

/// Quem aparece no histórico: `(id, nome)`.
pub async fn autores(db: &dyn DbPort, church_id: Uuid) -> Result<Vec<(String, String)>, AppError> {
    let stmt = Stmt::new(
        "SELECT m.id AS id, m.nome_completo AS nome FROM membros m WHERE m.church_id = ? AND EXISTS \
         (SELECT 1 FROM auditoria_acoes a WHERE a.church_id = m.church_id AND a.actor_user_id = m.id) \
         ORDER BY m.nome_completo COLLATE NOCASE",
    )
    .bind(church_id);
    let result = db.query(stmt).await?;
    Ok(result
        .rows
        .iter()
        .map(|r| Ok((r.text("id")?, r.text("nome")?)))
        .collect::<Result<_, DbError>>()?)
}

/// Membros ativos por vínculo: `(vinculo, total)`.
pub async fn membros_ativos(
    db: &dyn DbPort,
    church_id: Uuid,
) -> Result<Vec<(String, i64)>, AppError> {
    let stmt = Stmt::new(
        "SELECT vinculo, COUNT(*) AS total FROM membros WHERE church_id = ? AND ativo = 1 \
         AND anonimizado_em IS NULL GROUP BY vinculo ORDER BY vinculo",
    )
    .bind(church_id);
    let result = db.query(stmt).await?;
    Ok(result
        .rows
        .iter()
        .map(|r| Ok((r.text("vinculo")?, r.int("total")?)))
        .collect::<Result<_, DbError>>()?)
}

/// Entradas do mês por fundo, sem identificar quem contribuiu: `(fundo, centavos)`.
/// Estorno de entrada desconta; saldo inicial não é contribuição.
pub async fn contribuicoes(
    db: &dyn DbPort,
    church_id: Uuid,
    competencia: &str,
) -> Result<Vec<(String, i64)>, AppError> {
    let stmt = Stmt::new(
        "SELECT f.nome AS fundo, SUM(CASE WHEN l.tipo = 'ENTRADA' THEN l.valor_centavos \
           ELSE -l.valor_centavos END) AS total \
         FROM lancamentos_financeiros l \
         JOIN fundos f ON f.id = l.fundo_id AND f.church_id = l.church_id \
         LEFT JOIN lancamentos_financeiros o ON o.id = l.lancamento_estornado_id AND o.church_id = l.church_id \
         WHERE l.church_id = ? AND l.competencia = ? AND l.categoria <> 'SALDO_INICIAL' \
           AND (l.tipo = 'ENTRADA' OR o.tipo = 'ENTRADA') \
         GROUP BY f.id, f.nome ORDER BY f.nome",
    )
    .bind(church_id)
    .bind(competencia);
    let result = db.query(stmt).await?;
    Ok(result
        .rows
        .iter()
        .map(|r| Ok((r.text("fundo")?, r.int("total")?)))
        .collect::<Result<_, DbError>>()?)
}

pub async fn igreja(db: &dyn DbPort, church_id: Uuid) -> Result<Option<DadosIgreja>, AppError> {
    let stmt =
        Stmt::new("SELECT nome, endereco FROM configuracoes WHERE church_id = ?").bind(church_id);
    let result = db.query(stmt).await?;
    Ok(result
        .rows
        .first()
        .map(|r| {
            Ok::<_, DbError>(DadosIgreja {
                nome: r.text("nome")?,
                endereco: r.opt_text("endereco")?,
            })
        })
        .transpose()?)
}

pub async fn gravar_igreja(
    db: &dyn DbPort,
    church_id: Uuid,
    dados: &DadosIgreja,
) -> Result<(), AppError> {
    let stmt = Stmt::new(
        "INSERT INTO configuracoes (church_id, nome, endereco) VALUES (?, ?, ?) \
         ON CONFLICT(church_id) DO UPDATE SET nome = excluded.nome, endereco = excluded.endereco",
    )
    .bind(church_id)
    .bind(dados.nome.as_str())
    .bind(dados.endereco.clone());
    db.query(stmt).await?;
    Ok(())
}

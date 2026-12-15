//! Comunicados. Toda query filtra por `church_id`.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, Row, Stmt};
use crate::domain::comunicados::DadosComunicado;
use crate::domain::shared::AppError;
use crate::infrastructure::sql::auditoria::{AcaoAuditada, registrar, registrar_se_alterou};
use crate::infrastructure::sql::pagina_e_total;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comunicado {
    pub id: String,
    pub titulo: String,
    pub conteudo: String,
    pub imagem_key: Option<String>,
    pub estado: String,
    pub publica_em: Option<String>,
    pub expira_em: Option<String>,
}

const COLUNAS: &str = "id, titulo, conteudo, imagem_key, estado, publica_em, expira_em";
/// O primeiro `?` libera tudo para quem gerencia; os demais veem o publicado e vigente.
const VISIVEL: &str = "(? = 1 OR (estado = 'PUBLICADO' AND publica_em <= ? \
                       AND (expira_em IS NULL OR expira_em >= ?)))";

fn ler(r: &Row) -> Result<Comunicado, DbError> {
    Ok(Comunicado {
        id: r.text("id")?,
        titulo: r.text("titulo")?,
        conteudo: r.text("conteudo")?,
        imagem_key: r.opt_text("imagem_key")?,
        estado: r.text("estado")?,
        publica_em: r.opt_text("publica_em")?,
        expira_em: r.opt_text("expira_em")?,
    })
}

/// Recorte de quem consulta.
#[derive(Debug, Clone, Copy)]
pub struct Visao<'a> {
    pub church_id: Uuid,
    pub gestao: bool,
    pub hoje: &'a str,
}

fn visivel(sql: String, v: Visao<'_>) -> Stmt {
    Stmt::new(sql)
        .bind(v.church_id)
        .bind(v.gestao)
        .bind(v.hoje)
        .bind(v.hoje)
}

pub async fn listar(
    db: &dyn DbPort,
    v: Visao<'_>,
    limite: i64,
    offset: i64,
) -> Result<(Vec<Comunicado>, i64), AppError> {
    let pagina = visivel(
        format!(
            "SELECT {COLUNAS} FROM comunicados WHERE church_id = ? AND {VISIVEL} \
             ORDER BY COALESCE(publica_em, substr(created_at, 1, 10)) DESC, created_at DESC, id DESC \
             LIMIT ? OFFSET ?"
        ),
        v,
    )
    .bind(limite)
    .bind(offset);
    let total = visivel(
        format!("SELECT COUNT(*) AS total FROM comunicados WHERE church_id = ? AND {VISIVEL}"),
        v,
    );
    pagina_e_total(db.batch(vec![pagina, total]).await?, ler)
}

pub async fn obter(
    db: &dyn DbPort,
    v: Visao<'_>,
    id: Uuid,
) -> Result<Option<Comunicado>, AppError> {
    let stmt = visivel(
        format!("SELECT {COLUNAS} FROM comunicados WHERE church_id = ? AND {VISIVEL} AND id = ?"),
        v,
    )
    .bind(id);
    Ok(db.query(stmt).await?.rows.first().map(ler).transpose()?)
}

pub async fn criar(
    db: &dyn DbPort,
    dados: &DadosComunicado,
    estado: &str,
    auditoria: AcaoAuditada<'_>,
) -> Result<(), AppError> {
    let stmt = Stmt::new(
        "INSERT INTO comunicados (id, church_id, titulo, conteudo, imagem_key, estado, publica_em, \
         expira_em, autor_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(auditoria.entidade_id)
    .bind(auditoria.church_id)
    .bind(dados.titulo.as_str())
    .bind(dados.conteudo.as_str())
    .bind(dados.imagem_key.clone())
    .bind(estado)
    .bind(dados.publica_em.clone())
    .bind(dados.expira_em.clone())
    .bind(auditoria.ator)
    .bind(auditoria.em)
    .bind(auditoria.em);
    db.transaction(vec![stmt, registrar(auditoria)]).await?;
    Ok(())
}

pub async fn atualizar(
    db: &dyn DbPort,
    dados: &DadosComunicado,
    auditoria: AcaoAuditada<'_>,
) -> Result<(), AppError> {
    let stmt = Stmt::new(
        "UPDATE comunicados SET titulo = ?, conteudo = ?, imagem_key = ?, publica_em = ?, \
         expira_em = ?, updated_at = ? WHERE id = ? AND church_id = ?",
    )
    .bind(dados.titulo.as_str())
    .bind(dados.conteudo.as_str())
    .bind(dados.imagem_key.clone())
    .bind(dados.publica_em.clone())
    .bind(dados.expira_em.clone())
    .bind(auditoria.em)
    .bind(auditoria.entidade_id)
    .bind(auditoria.church_id);
    db.transaction(vec![stmt, registrar_se_alterou(auditoria)])
        .await?;
    Ok(())
}

/// Muda o estado somente a partir de um estado de origem; `false` quando não mudou.
pub async fn mudar_estado(
    db: &dyn DbPort,
    publicar: bool,
    hoje: &str,
    auditoria: AcaoAuditada<'_>,
) -> Result<bool, AppError> {
    let sql = if publicar {
        "UPDATE comunicados SET estado = 'PUBLICADO', publica_em = COALESCE(publica_em, ?), \
         updated_at = ? WHERE id = ? AND church_id = ? AND estado <> 'PUBLICADO'"
    } else {
        "UPDATE comunicados SET estado = 'RETIRADO', publica_em = COALESCE(publica_em, ?), \
         updated_at = ? WHERE id = ? AND church_id = ? AND estado = 'PUBLICADO'"
    };
    let stmt = Stmt::new(sql)
        .bind(hoje)
        .bind(auditoria.em)
        .bind(auditoria.entidade_id)
        .bind(auditoria.church_id);
    let results = db
        .transaction(vec![stmt, registrar_se_alterou(auditoria)])
        .await?;
    Ok(results.first().is_some_and(|r| r.rows_affected == 1))
}

pub async fn imagens_usadas(db: &dyn DbPort, church_id: Uuid) -> Result<Vec<String>, AppError> {
    let stmt = Stmt::new(
        "SELECT imagem_key FROM comunicados WHERE church_id = ? AND imagem_key IS NOT NULL",
    )
    .bind(church_id);
    let result = db.query(stmt).await?;
    let mut keys = Vec::new();
    for row in &result.rows {
        keys.push(row.text("imagem_key")?);
    }
    Ok(keys)
}

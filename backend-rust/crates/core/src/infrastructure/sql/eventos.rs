//! Eventos e inscrições. Toda query filtra por `church_id`.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, Row, Stmt};
use crate::domain::eventos::DadosEvento;
use crate::domain::shared::AppError;
use crate::infrastructure::sql::auditoria::{AcaoAuditada, registrar, registrar_se_alterou};
use crate::infrastructure::sql::pagina_e_total;

/// Teto de eventos de um mês na agenda.
const MAX_EVENTOS_MES: i64 = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    pub id: String,
    pub titulo: String,
    pub descricao: Option<String>,
    pub inicio: String,
    pub fim: String,
    pub local: Option<String>,
    pub responsavel: Option<String>,
    pub estado: String,
    pub inscrito: bool,
    pub total_inscritos: i64,
}

/// O primeiro `?` é o membro da sessão.
const SELECT: &str = "SELECT e.id AS id, e.titulo AS titulo, e.descricao AS descricao, \
    e.inicio AS inicio, e.fim AS fim, e.local AS local, e.responsavel AS responsavel, \
    e.estado AS estado, \
    EXISTS (SELECT 1 FROM inscricoes i WHERE i.evento_id = e.id AND i.membro_id = ?) AS inscrito, \
    (SELECT COUNT(*) FROM inscricoes i WHERE i.evento_id = e.id) AS total_inscritos \
    FROM eventos e";

fn ler(r: &Row) -> Result<Evento, DbError> {
    Ok(Evento {
        id: r.text("id")?,
        titulo: r.text("titulo")?,
        descricao: r.opt_text("descricao")?,
        inicio: r.text("inicio")?,
        fim: r.text("fim")?,
        local: r.opt_text("local")?,
        responsavel: r.opt_text("responsavel")?,
        estado: r.text("estado")?,
        inscrito: r.int("inscrito")? == 1,
        total_inscritos: r.int("total_inscritos")?,
    })
}

/// Recorte de quem consulta. Rascunho só aparece para quem gerencia.
#[derive(Debug, Clone, Copy)]
pub struct Visao {
    pub church_id: Uuid,
    pub membro_id: Uuid,
    pub gestao: bool,
}

/// Eventos que tocam o intervalo `[desde, ate)`.
pub async fn do_mes(
    db: &dyn DbPort,
    v: Visao,
    desde: &str,
    ate: &str,
) -> Result<Vec<Evento>, AppError> {
    let stmt = Stmt::new(format!(
        "{SELECT} WHERE e.church_id = ? AND (? = 1 OR e.estado <> 'RASCUNHO') \
         AND e.inicio < ? AND e.fim >= ? ORDER BY e.inicio, e.id LIMIT ?"
    ))
    .bind(v.membro_id)
    .bind(v.church_id)
    .bind(v.gestao)
    .bind(ate)
    .bind(desde)
    .bind(MAX_EVENTOS_MES);
    let result = db.query(stmt).await?;
    Ok(result.rows.iter().map(ler).collect::<Result<_, _>>()?)
}

pub async fn obter(db: &dyn DbPort, v: Visao, id: Uuid) -> Result<Option<Evento>, AppError> {
    let stmt = Stmt::new(format!(
        "{SELECT} WHERE e.church_id = ? AND (? = 1 OR e.estado <> 'RASCUNHO') AND e.id = ?"
    ))
    .bind(v.membro_id)
    .bind(v.church_id)
    .bind(v.gestao)
    .bind(id);
    Ok(db.query(stmt).await?.rows.first().map(ler).transpose()?)
}

/// Inscrições da própria pessoa: primeiro os eventos que ainda não terminaram.
pub async fn inscricoes(
    db: &dyn DbPort,
    v: Visao,
    agora: &str,
    limite: i64,
    offset: i64,
) -> Result<(Vec<Evento>, i64), AppError> {
    let minha = "EXISTS (SELECT 1 FROM inscricoes m WHERE m.evento_id = e.id AND m.membro_id = ?)";
    let pagina = Stmt::new(format!(
        "{SELECT} WHERE e.church_id = ? AND {minha} \
         ORDER BY e.fim < ?, e.inicio, e.id LIMIT ? OFFSET ?"
    ))
    .bind(v.membro_id)
    .bind(v.church_id)
    .bind(v.membro_id)
    .bind(agora)
    .bind(limite)
    .bind(offset);
    let total = Stmt::new(format!(
        "SELECT COUNT(*) AS total FROM eventos e WHERE e.church_id = ? AND {minha}"
    ))
    .bind(v.church_id)
    .bind(v.membro_id);
    pagina_e_total(db.batch(vec![pagina, total]).await?, ler)
}

pub async fn criar(
    db: &dyn DbPort,
    dados: &DadosEvento,
    estado: &str,
    auditoria: AcaoAuditada<'_>,
) -> Result<(), AppError> {
    let stmt = Stmt::new(
        "INSERT INTO eventos (id, church_id, titulo, descricao, inicio, fim, local, responsavel, \
         estado, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(auditoria.entidade_id)
    .bind(auditoria.church_id)
    .bind(dados.titulo.as_str())
    .bind(dados.descricao.clone())
    .bind(dados.inicio.as_str())
    .bind(dados.fim.as_str())
    .bind(dados.local.clone())
    .bind(dados.responsavel.clone())
    .bind(estado)
    .bind(auditoria.em)
    .bind(auditoria.em);
    db.transaction(vec![stmt, registrar(auditoria)]).await?;
    Ok(())
}

/// Evento cancelado não muda; `false` quando nada foi gravado.
pub async fn atualizar(
    db: &dyn DbPort,
    dados: &DadosEvento,
    auditoria: AcaoAuditada<'_>,
) -> Result<bool, AppError> {
    let stmt = Stmt::new(
        "UPDATE eventos SET titulo = ?, descricao = ?, inicio = ?, fim = ?, local = ?, \
         responsavel = ?, updated_at = ? WHERE id = ? AND church_id = ? AND estado <> 'CANCELADO'",
    )
    .bind(dados.titulo.as_str())
    .bind(dados.descricao.clone())
    .bind(dados.inicio.as_str())
    .bind(dados.fim.as_str())
    .bind(dados.local.clone())
    .bind(dados.responsavel.clone())
    .bind(auditoria.em)
    .bind(auditoria.entidade_id)
    .bind(auditoria.church_id);
    let results = db
        .transaction(vec![stmt, registrar_se_alterou(auditoria)])
        .await?;
    Ok(results.first().is_some_and(|r| r.rows_affected == 1))
}

/// Publica um rascunho ou cancela um publicado; `false` quando o estado não permite.
pub async fn mudar_estado(
    db: &dyn DbPort,
    de: &str,
    para: &str,
    auditoria: AcaoAuditada<'_>,
) -> Result<bool, AppError> {
    let stmt = Stmt::new(
        "UPDATE eventos SET estado = ?, updated_at = ? WHERE id = ? AND church_id = ? AND estado = ?",
    )
    .bind(para)
    .bind(auditoria.em)
    .bind(auditoria.entidade_id)
    .bind(auditoria.church_id)
    .bind(de);
    let results = db
        .transaction(vec![stmt, registrar_se_alterou(auditoria)])
        .await?;
    Ok(results.first().is_some_and(|r| r.rows_affected == 1))
}

/// Grava somente em evento publicado e não encerrado; repetir não duplica.
pub async fn inscrever(
    db: &dyn DbPort,
    v: Visao,
    evento_id: Uuid,
    agora: &str,
    em: &str,
) -> Result<(), AppError> {
    let stmt = Stmt::new(
        "INSERT OR IGNORE INTO inscricoes (evento_id, membro_id, church_id, created_at) \
         SELECT id, ?, church_id, ? FROM eventos \
         WHERE id = ? AND church_id = ? AND estado = 'PUBLICADO' AND fim >= ?",
    )
    .bind(v.membro_id)
    .bind(em)
    .bind(evento_id)
    .bind(v.church_id)
    .bind(agora);
    db.query(stmt).await?;
    Ok(())
}

pub async fn cancelar_inscricao(
    db: &dyn DbPort,
    v: Visao,
    evento_id: Uuid,
) -> Result<(), AppError> {
    let stmt =
        Stmt::new("DELETE FROM inscricoes WHERE evento_id = ? AND membro_id = ? AND church_id = ?")
            .bind(evento_id)
            .bind(v.membro_id)
            .bind(v.church_id);
    db.query(stmt).await?;
    Ok(())
}

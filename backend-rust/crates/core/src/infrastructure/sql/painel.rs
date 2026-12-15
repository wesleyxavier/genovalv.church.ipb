//! Leituras do painel e dos aniversariantes. Toda query filtra por `church_id`.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, Stmt};
use crate::domain::shared::AppError;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ProximoEvento {
    pub id: String,
    pub titulo: String,
    pub inicio: String,
    pub local: Option<String>,
    pub inscrito: bool,
}

/// Próximos eventos publicados e total das inscrições da pessoa que ainda não terminaram.
pub async fn proximos_eventos(
    db: &dyn DbPort,
    church_id: Uuid,
    membro_id: Uuid,
    agora: &str,
    limite: i64,
) -> Result<(Vec<ProximoEvento>, i64), AppError> {
    let proximos = Stmt::new(
        "SELECT e.id AS id, e.titulo AS titulo, e.inicio AS inicio, e.local AS local, \
         EXISTS (SELECT 1 FROM inscricoes i WHERE i.evento_id = e.id AND i.membro_id = ?) AS inscrito \
         FROM eventos e WHERE e.church_id = ? AND e.estado = 'PUBLICADO' AND e.fim >= ? \
         ORDER BY e.inicio, e.id LIMIT ?",
    )
    .bind(membro_id)
    .bind(church_id)
    .bind(agora)
    .bind(limite);
    let inscricoes = Stmt::new(
        "SELECT COUNT(*) AS total FROM inscricoes i JOIN eventos e ON e.id = i.evento_id \
         AND e.church_id = i.church_id WHERE i.church_id = ? AND i.membro_id = ? \
         AND e.estado = 'PUBLICADO' AND e.fim >= ?",
    )
    .bind(church_id)
    .bind(membro_id)
    .bind(agora);
    let mut results = db.batch(vec![proximos, inscricoes]).await?.into_iter();
    let eventos = results
        .next()
        .unwrap_or_default()
        .rows
        .iter()
        .map(|r| {
            Ok(ProximoEvento {
                id: r.text("id")?,
                titulo: r.text("titulo")?,
                inicio: r.text("inicio")?,
                local: r.opt_text("local")?,
                inscrito: r.int("inscrito")? == 1,
            })
        })
        .collect::<Result<_, DbError>>()?;
    let total = match results.next().unwrap_or_default().rows.first() {
        Some(row) => row.int("total")?,
        None => 0,
    };
    Ok((eventos, total))
}

/// Datas que delimitam os contadores do painel administrativo.
#[derive(Debug, Clone, Copy)]
pub struct Janela<'a> {
    pub church_id: Uuid,
    /// Data civil de São Paulo.
    pub hoje: &'a str,
    /// Data e hora civis de São Paulo.
    pub agora: &'a str,
    /// Instante UTC, para os convites.
    pub agora_utc: &'a str,
    pub mes_desde: &'a str,
    pub mes_ate: &'a str,
    /// Publicado depois desta data conta como aviso da semana.
    pub semana: &'a str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contadores {
    pub membros: i64,
    pub eventos: i64,
    pub avisos: i64,
    pub comunicados_rascunho: i64,
    pub eventos_rascunho: i64,
    pub convites_sem_uso: i64,
    pub avisos_na_semana: i64,
}

const VIGENTE: &str = "SELECT COUNT(*) FROM comunicados WHERE church_id = ? AND estado = 'PUBLICADO' \
     AND publica_em <= ? AND (expira_em IS NULL OR expira_em >= ?)";

pub async fn contadores(db: &dyn DbPort, j: Janela<'_>) -> Result<Contadores, AppError> {
    let stmt = Stmt::new(format!(
        "SELECT \
         (SELECT COUNT(*) FROM membros WHERE church_id = ? AND ativo = 1 AND anonimizado_em IS NULL) AS membros, \
         (SELECT COUNT(*) FROM eventos WHERE church_id = ? AND estado = 'PUBLICADO' \
           AND inicio >= ? AND inicio < ?) AS eventos, \
         ({VIGENTE}) AS avisos, \
         (SELECT COUNT(*) FROM comunicados WHERE church_id = ? AND estado = 'RASCUNHO') AS comunicados_rascunho, \
         (SELECT COUNT(*) FROM eventos WHERE church_id = ? AND estado = 'RASCUNHO' AND fim >= ?) AS eventos_rascunho, \
         (SELECT COUNT(DISTINCT membro_id) FROM convites_acesso WHERE church_id = ? AND usado_em IS NULL \
           AND expires_at > ?) AS convites_sem_uso, \
         ({VIGENTE} AND publica_em > ?) AS avisos_na_semana"
    ))
    .bind(j.church_id)
    .bind(j.church_id)
    .bind(j.mes_desde)
    .bind(j.mes_ate)
    .bind(j.church_id)
    .bind(j.hoje)
    .bind(j.hoje)
    .bind(j.church_id)
    .bind(j.church_id)
    .bind(j.agora)
    .bind(j.church_id)
    .bind(j.agora_utc)
    .bind(j.church_id)
    .bind(j.hoje)
    .bind(j.hoje)
    .bind(j.semana);
    let result = db.query(stmt).await?;
    let Some(row) = result.rows.first() else {
        return Ok(Contadores::default());
    };
    Ok(Contadores {
        membros: row.int("membros")?,
        eventos: row.int("eventos")?,
        avisos: row.int("avisos")?,
        comunicados_rascunho: row.int("comunicados_rascunho")?,
        eventos_rascunho: row.int("eventos_rascunho")?,
        convites_sem_uso: row.int("convites_sem_uso")?,
        avisos_na_semana: row.int("avisos_na_semana")?,
    })
}

/// Quem nasceu no mês `MM`: `(id, nome, data de nascimento)`, na ordem do dia.
pub async fn aniversariantes(
    db: &dyn DbPort,
    church_id: Uuid,
    mes: &str,
) -> Result<Vec<(String, String, String)>, AppError> {
    let stmt = Stmt::new(
        "SELECT m.id AS id, m.nome_completo AS nome, x.data_nascimento AS data FROM membros_extra x \
         JOIN membros m ON m.id = x.membro_id AND m.church_id = x.church_id \
         WHERE x.church_id = ? AND m.ativo = 1 AND m.anonimizado_em IS NULL \
         AND substr(x.data_nascimento, 6, 2) = ? \
         ORDER BY substr(x.data_nascimento, 9, 2), m.nome_completo COLLATE NOCASE LIMIT 500",
    )
    .bind(church_id)
    .bind(mes);
    let result = db.query(stmt).await?;
    Ok(result
        .rows
        .iter()
        .map(|r| Ok((r.text("id")?, r.text("nome")?, r.text("data")?)))
        .collect::<Result<_, DbError>>()?)
}

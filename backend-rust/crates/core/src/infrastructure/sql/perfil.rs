//! Perfil próprio e famílias. Toda query filtra por `church_id`.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, Stmt};
use crate::domain::shared::AppError;
use crate::infrastructure::sql::auditoria::{AcaoAuditada, registrar};

/// Campos que a própria pessoa altera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosPerfil {
    pub nome_completo: String,
    pub telefone: Option<String>,
    pub data_nascimento: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Familia {
    pub id: String,
    pub nome: String,
    pub total: i64,
}

/// Destino de um membro na organização por família.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestinoFamilia {
    Nenhuma,
    Existente(Uuid),
    Nova { id: Uuid, nome: String },
}

/// Família sem pessoas deixa de existir.
pub fn apagar_familias_vazias(church_id: Uuid) -> Stmt {
    Stmt::new(
        "DELETE FROM familias WHERE church_id = ? AND NOT EXISTS \
         (SELECT 1 FROM membros_extra x WHERE x.familia_id = familias.id)",
    )
    .bind(church_id)
}

pub async fn atualizar(
    db: &dyn DbPort,
    dados: &DadosPerfil,
    auditoria: AcaoAuditada<'_>,
) -> Result<(), AppError> {
    let membro = Stmt::new(
        "UPDATE membros SET nome_completo = ?, telefone = ?, updated_at = ? \
         WHERE id = ? AND church_id = ? AND anonimizado_em IS NULL",
    )
    .bind(dados.nome_completo.as_str())
    .bind(dados.telefone.clone())
    .bind(auditoria.em)
    .bind(auditoria.ator)
    .bind(auditoria.church_id);
    let extra = Stmt::new(
        "INSERT INTO membros_extra (membro_id, church_id, data_nascimento) SELECT ?, ?, ? WHERE changes() = 1 \
         ON CONFLICT(membro_id) DO UPDATE SET data_nascimento = excluded.data_nascimento",
    )
    .bind(auditoria.ator)
    .bind(auditoria.church_id)
    .bind(dados.data_nascimento.clone());
    db.transaction(vec![membro, extra, registrar(auditoria)])
        .await?;
    Ok(())
}

pub async fn familias(db: &dyn DbPort, church_id: Uuid) -> Result<Vec<Familia>, AppError> {
    let stmt = Stmt::new(
        "SELECT f.id AS id, f.nome AS nome, COUNT(x.membro_id) AS total FROM familias f \
         LEFT JOIN membros_extra x ON x.familia_id = f.id AND x.church_id = f.church_id \
         WHERE f.church_id = ? GROUP BY f.id, f.nome ORDER BY f.nome",
    )
    .bind(church_id);
    let result = db.query(stmt).await?;
    Ok(result
        .rows
        .iter()
        .map(|r| {
            Ok(Familia {
                id: r.text("id")?,
                nome: r.text("nome")?,
                total: r.int("total")?,
            })
        })
        .collect::<Result<_, DbError>>()?)
}

pub async fn familia_existe(db: &dyn DbPort, church_id: Uuid, id: Uuid) -> Result<bool, AppError> {
    let stmt = Stmt::new("SELECT id FROM familias WHERE id = ? AND church_id = ?")
        .bind(id)
        .bind(church_id);
    Ok(!db.query(stmt).await?.rows.is_empty())
}

pub async fn definir_familia(
    db: &dyn DbPort,
    destino: &DestinoFamilia,
    auditoria: AcaoAuditada<'_>,
) -> Result<(), AppError> {
    let church_id = auditoria.church_id;
    let membro_id = auditoria.entidade_id;
    let mut stmts = Vec::new();
    let familia_id = match destino {
        DestinoFamilia::Nenhuma => None,
        DestinoFamilia::Existente(id) => Some(*id),
        DestinoFamilia::Nova { id, nome } => {
            stmts.push(
                Stmt::new("INSERT INTO familias (id, church_id, nome) VALUES (?, ?, ?)")
                    .bind(*id)
                    .bind(church_id)
                    .bind(nome.as_str()),
            );
            Some(*id)
        }
    };
    stmts.push(
        Stmt::new(
            "INSERT INTO membros_extra (membro_id, church_id, familia_id) VALUES (?, ?, ?) \
             ON CONFLICT(membro_id) DO UPDATE SET familia_id = excluded.familia_id",
        )
        .bind(membro_id)
        .bind(church_id)
        .bind(familia_id.map(|id| id.to_string())),
    );
    stmts.push(apagar_familias_vazias(church_id));
    stmts.push(registrar(auditoria));
    db.transaction(stmts).await.map_err(|e| match e {
        DbError::Unique(_) => AppError::conflito("ERR_FAMILIA_DUPLICADA"),
        outro => outro.into(),
    })?;
    Ok(())
}

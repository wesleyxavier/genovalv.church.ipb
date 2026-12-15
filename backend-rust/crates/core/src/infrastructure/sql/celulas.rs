//! Repositório SQL de células. Toda query filtra por `church_id`.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, QueryResult, Row, Stmt};
use crate::domain::celulas::{
    Alcance, Celula, CelulaDetalhe, DadosCelula, DadosReuniao, Participante, Reuniao,
};
use crate::domain::shared::AppError;

const CELULAS: &str = "SELECT c.id, c.nome, c.lider_id, l.nome_exibicao AS lider_nome, c.anfitriao_nome, \
     c.dia_semana, c.horario, c.ativa, (SELECT COUNT(*) FROM celula_membros p JOIN membros a \
       ON a.id = p.membro_id AND a.church_id = p.church_id \
       WHERE p.church_id = c.church_id AND p.celula_id = c.id AND a.ativo = 1) AS total_membros \
     FROM celulas c JOIN membros l ON l.id = c.lider_id AND l.church_id = c.church_id \
     WHERE c.church_id = ? AND (? IS NULL OR c.lider_id = ?)";

/// Membro ativo da igreja, com dois parâmetros: `id` e `church_id`.
const MEMBRO_ATIVO: &str =
    "EXISTS (SELECT 1 FROM membros WHERE id = ? AND church_id = ? AND ativo = 1)";

fn linhas(results: &[QueryResult], i: usize) -> &[Row] {
    results.get(i).map_or(&[][..], |r| &r.rows)
}

fn celulas_stmt(sql: String, alcance: Alcance) -> Stmt {
    let lider = alcance.lider.map(|id| id.to_string());
    Stmt::new(sql)
        .bind(alcance.church_id)
        .bind(lider.clone())
        .bind(lider)
}

fn celula(row: &Row) -> Result<Celula, DbError> {
    Ok(Celula {
        id: row.text("id")?,
        nome: row.text("nome")?,
        lider_id: row.text("lider_id")?,
        lider_nome: row.text("lider_nome")?,
        anfitriao_nome: row.text("anfitriao_nome")?,
        dia_semana: row.int("dia_semana")?,
        horario: row.text("horario")?,
        ativa: row.int("ativa")? == 1,
        total_membros: row.int("total_membros")?,
    })
}

/// Resultado de gravar uma reunião.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gravacao {
    Gravada,
    /// Já existe reunião na data.
    DataRepetida,
    Inexistente,
}

pub struct SqlCelulaRepository<'a> {
    pub db: &'a dyn DbPort,
}

impl SqlCelulaRepository<'_> {
    async fn gravou(&self, stmt: Stmt) -> Result<bool, AppError> {
        Ok(self.db.query(stmt).await?.rows_affected == 1)
    }

    /// Ativas primeiro, na ordem da semana.
    pub async fn celulas(&self, alcance: Alcance) -> Result<Vec<Celula>, AppError> {
        let sql = format!(
            "{CELULAS} ORDER BY c.ativa DESC, c.dia_semana, c.horario, c.nome COLLATE NOCASE, c.id"
        );
        let result = self.db.query(celulas_stmt(sql, alcance)).await?;
        Ok(result.rows.iter().map(celula).collect::<Result<_, _>>()?)
    }

    pub async fn celula(
        &self,
        alcance: Alcance,
        id: Uuid,
    ) -> Result<Option<CelulaDetalhe>, AppError> {
        let cabecalho = celulas_stmt(format!("{CELULAS} AND c.id = ?"), alcance).bind(id);
        let membros = Stmt::new(
            "SELECT a.id AS membro_id, a.nome_completo AS nome FROM celula_membros p \
             JOIN membros a ON a.id = p.membro_id AND a.church_id = p.church_id \
             WHERE p.church_id = ? AND p.celula_id = ? AND a.ativo = 1 \
             ORDER BY a.nome_completo COLLATE NOCASE, a.id",
        )
        .bind(alcance.church_id)
        .bind(id);
        let results = self.db.batch(vec![cabecalho, membros]).await?;
        let Some(row) = linhas(&results, 0).first() else {
            return Ok(None);
        };
        let membros = linhas(&results, 1)
            .iter()
            .map(|r| {
                Ok(Participante {
                    membro_id: r.text("membro_id")?,
                    nome: r.text("nome")?,
                })
            })
            .collect::<Result<_, DbError>>()?;
        Ok(Some(CelulaDetalhe {
            celula: celula(row)?,
            membros,
        }))
    }

    /// `false`: o líder não é um membro ativo da igreja.
    pub async fn criar(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosCelula,
        agora: &str,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(format!(
            "INSERT INTO celulas (id, church_id, nome, lider_id, anfitriao_nome, dia_semana, horario, \
             ativa, created_at, updated_at) SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ? WHERE {MEMBRO_ATIVO}"
        ))
        .bind(id)
        .bind(church_id)
        .bind(dados.nome.as_str())
        .bind(dados.lider_id)
        .bind(dados.anfitriao_nome.as_str())
        .bind(dados.dia_semana)
        .bind(dados.horario.as_str())
        .bind(dados.ativa)
        .bind(agora)
        .bind(agora)
        .bind(dados.lider_id)
        .bind(church_id);
        self.gravou(stmt).await
    }

    pub async fn atualizar(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosCelula,
        agora: &str,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(format!(
            "UPDATE celulas SET nome = ?, lider_id = ?, anfitriao_nome = ?, dia_semana = ?, horario = ?, \
             ativa = ?, updated_at = ? WHERE id = ? AND church_id = ? AND {MEMBRO_ATIVO}"
        ))
        .bind(dados.nome.as_str())
        .bind(dados.lider_id)
        .bind(dados.anfitriao_nome.as_str())
        .bind(dados.dia_semana)
        .bind(dados.horario.as_str())
        .bind(dados.ativa)
        .bind(agora)
        .bind(id)
        .bind(church_id)
        .bind(dados.lider_id)
        .bind(church_id);
        self.gravou(stmt).await
    }

    /// `false`: o participante não é um membro ativo. Participação repetida é sucesso.
    pub async fn adicionar(
        &self,
        church_id: Uuid,
        celula_id: Uuid,
        membro_id: Uuid,
        agora: &str,
    ) -> Result<bool, AppError> {
        let inserir = Stmt::new(format!(
            "INSERT OR IGNORE INTO celula_membros (celula_id, membro_id, church_id, created_at) \
             SELECT id, ?, church_id, ? FROM celulas WHERE id = ? AND church_id = ? AND {MEMBRO_ATIVO}"
        ))
        .bind(membro_id)
        .bind(agora)
        .bind(celula_id)
        .bind(church_id)
        .bind(membro_id)
        .bind(church_id);
        let participa = Stmt::new(
            "SELECT membro_id FROM celula_membros WHERE church_id = ? AND celula_id = ? AND membro_id = ?",
        )
        .bind(church_id)
        .bind(celula_id)
        .bind(membro_id);
        let results = self.db.transaction(vec![inserir, participa]).await?;
        Ok(!linhas(&results, 1).is_empty())
    }

    pub async fn remover(
        &self,
        church_id: Uuid,
        celula_id: Uuid,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        let stmt = Stmt::new(
            "DELETE FROM celula_membros WHERE church_id = ? AND celula_id = ? AND membro_id = ?",
        )
        .bind(church_id)
        .bind(celula_id)
        .bind(membro_id);
        self.db.query(stmt).await?;
        Ok(())
    }

    /// Histórico, da reunião mais recente para a mais antiga.
    pub async fn reunioes(
        &self,
        church_id: Uuid,
        celula_id: Uuid,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Reuniao>, i64), AppError> {
        let total = Stmt::new(
            "SELECT COUNT(*) AS total FROM celula_reunioes WHERE church_id = ? AND celula_id = ?",
        )
        .bind(church_id)
        .bind(celula_id);
        let pagina = Stmt::new(
            "SELECT id, data_reuniao, presentes_qtd, visitantes_qtd, oferta_centavos, pedidos_oracao \
             FROM celula_reunioes WHERE church_id = ? AND celula_id = ? \
             ORDER BY data_reuniao DESC LIMIT ? OFFSET ?",
        )
        .bind(church_id)
        .bind(celula_id)
        .bind(limite)
        .bind(offset);
        let results = self.db.batch(vec![total, pagina]).await?;
        let total = match linhas(&results, 0).first() {
            Some(row) => row.int("total")?,
            None => 0,
        };
        let itens = linhas(&results, 1)
            .iter()
            .map(|r| {
                Ok(Reuniao {
                    id: r.text("id")?,
                    data_reuniao: r.text("data_reuniao")?,
                    presentes_qtd: r.int("presentes_qtd")?,
                    visitantes_qtd: r.int("visitantes_qtd")?,
                    oferta_centavos: r.int("oferta_centavos")?,
                    pedidos_oracao: r.opt_text("pedidos_oracao")?,
                })
            })
            .collect::<Result<_, DbError>>()?;
        Ok((itens, total))
    }

    pub async fn registrar(
        &self,
        church_id: Uuid,
        celula_id: Uuid,
        id: Uuid,
        dados: &DadosReuniao,
        autor: Uuid,
        agora: &str,
    ) -> Result<Gravacao, AppError> {
        let stmt = Stmt::new(
            "INSERT INTO celula_reunioes (id, church_id, celula_id, data_reuniao, presentes_qtd, \
             visitantes_qtd, oferta_centavos, pedidos_oracao, registrado_por, created_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (celula_id, data_reuniao) DO NOTHING",
        )
        .bind(id)
        .bind(church_id)
        .bind(celula_id)
        .bind(dados.data_reuniao.as_str())
        .bind(dados.presentes_qtd)
        .bind(dados.visitantes_qtd)
        .bind(dados.oferta_centavos)
        .bind(dados.pedidos_oracao.clone())
        .bind(autor)
        .bind(agora);
        Ok(if self.gravou(stmt).await? {
            Gravacao::Gravada
        } else {
            Gravacao::DataRepetida
        })
    }

    pub async fn corrigir(
        &self,
        church_id: Uuid,
        celula_id: Uuid,
        id: Uuid,
        dados: &DadosReuniao,
    ) -> Result<Gravacao, AppError> {
        let atualizar = Stmt::new(
            "UPDATE celula_reunioes SET data_reuniao = ?, presentes_qtd = ?, visitantes_qtd = ?, \
             oferta_centavos = ?, pedidos_oracao = ? WHERE id = ? AND church_id = ? AND celula_id = ? \
             AND NOT EXISTS (SELECT 1 FROM celula_reunioes o WHERE o.church_id = celula_reunioes.church_id \
               AND o.celula_id = celula_reunioes.celula_id AND o.data_reuniao = ? AND o.id <> celula_reunioes.id)",
        )
        .bind(dados.data_reuniao.as_str())
        .bind(dados.presentes_qtd)
        .bind(dados.visitantes_qtd)
        .bind(dados.oferta_centavos)
        .bind(dados.pedidos_oracao.clone())
        .bind(id)
        .bind(church_id)
        .bind(celula_id)
        .bind(dados.data_reuniao.as_str());
        let existe = Stmt::new(
            "SELECT id FROM celula_reunioes WHERE id = ? AND church_id = ? AND celula_id = ?",
        )
        .bind(id)
        .bind(church_id)
        .bind(celula_id);
        let results = self.db.transaction(vec![atualizar, existe]).await?;
        Ok(if results.first().is_some_and(|r| r.rows_affected == 1) {
            Gravacao::Gravada
        } else if linhas(&results, 1).is_empty() {
            Gravacao::Inexistente
        } else {
            Gravacao::DataRepetida
        })
    }
}

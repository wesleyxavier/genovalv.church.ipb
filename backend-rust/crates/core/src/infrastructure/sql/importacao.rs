//! Repositório SQL da importação. Cada lote é uma única transação: registros e
//! `importacao_lotes` são gravados juntos ou não são gravados.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, QueryResult, Stmt};
use crate::domain::importacao::{
    CATEGORIA_SALDO_INICIAL, Lote, MembroImportado, ResultadoLote, SaldoImportado,
};
use crate::domain::membros::CONSENTIMENTO_VERSAO;

/// Existe saldo inicial não estornado no fundo e na competência.
const SALDO_VIGENTE: &str = "SELECT 1 FROM lancamentos_financeiros l \
     WHERE l.church_id = ? AND l.fundo_id = ? AND l.competencia = ? AND l.categoria = ? \
     AND l.tipo = 'ENTRADA' AND NOT EXISTS (SELECT 1 FROM lancamentos_financeiros e \
     WHERE e.church_id = l.church_id AND e.lancamento_estornado_id = l.id)";

/// Quem envia e quando.
#[derive(Debug, Clone, Copy)]
pub struct Gravacao<'a> {
    pub church_id: Uuid,
    pub user_id: Uuid,
    pub agora: &'a str,
    pub lote: &'a Lote,
}

/// Lote já gravado: hash do conteúdo e resultado original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoteGravado {
    pub request_hash: String,
    pub resultado: ResultadoLote,
}

fn selecionar_lote(church_id: Uuid, lote: &Lote) -> Stmt {
    Stmt::new(
        "SELECT request_hash, lote_seq, inseridos, ignorados FROM importacao_lotes \
         WHERE church_id = ? AND import_id = ? AND lote_seq = ?",
    )
    .bind(church_id)
    .bind(lote.import_id)
    .bind(lote.lote_seq)
}

fn lote_gravado(result: Option<&QueryResult>) -> Result<Option<LoteGravado>, DbError> {
    let Some(row) = result.and_then(|r| r.rows.first()) else {
        return Ok(None);
    };
    Ok(Some(LoteGravado {
        request_hash: row.text("request_hash")?,
        resultado: ResultadoLote {
            lote_seq: row.int("lote_seq")?,
            inseridos: row.int("inseridos")?,
            ignorados: row.int("ignorados")?,
        },
    }))
}

/// Grava o resultado do lote a partir das linhas realmente inseridas em `tabela`.
/// Com `completo`, inserir menos que o total viola o `CHECK` e desfaz a transação.
fn registrar_lote(g: Gravacao<'_>, tabela: &str, ids: &[Uuid], completo: bool) -> Stmt {
    let marcas = vec!["?"; ids.len()].join(", ");
    let inseridos = if completo {
        "CASE WHEN n.q = ? THEN n.q ELSE -1 END"
    } else {
        "MIN(n.q, ?)"
    };
    let total = ids.len() as i64;
    let mut stmt = Stmt::new(format!(
        "INSERT INTO importacao_lotes (import_id, lote_seq, church_id, tipo, request_hash, \
         inseridos, ignorados, criado_por, created_at) \
         SELECT ?, ?, ?, ?, ?, {inseridos}, ? - n.q, ?, ? \
         FROM (SELECT COUNT(*) AS q FROM {tabela} WHERE church_id = ? AND id IN ({marcas})) AS n"
    ))
    .bind(g.lote.import_id)
    .bind(g.lote.lote_seq)
    .bind(g.church_id)
    .bind(g.lote.tipo.as_str())
    .bind(g.lote.hash.as_str())
    .bind(total)
    .bind(total)
    .bind(g.user_id)
    .bind(g.agora)
    .bind(g.church_id);
    stmt.args.extend(ids.iter().map(|id| (*id).into()));
    stmt
}

/// CPF já cadastrado na igreja: a linha é ignorada (design D28).
fn inserir_membro(g: Gravacao<'_>, id: Uuid, m: &MembroImportado) -> Stmt {
    let d = &m.dados;
    Stmt::new(
        "INSERT INTO membros (id, church_id, nome_completo, nome_exibicao, cpf, telefone, email, \
         data_batismo, perfil, vinculo, consentimento_lgpd_versao, consentimento_lgpd_em, \
         created_at, updated_at) SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ? \
         WHERE NOT EXISTS (SELECT 1 FROM membros WHERE church_id = ? AND cpf = ?)",
    )
    .bind(id)
    .bind(g.church_id)
    .bind(d.nome_completo.as_str())
    .bind(d.nome_exibicao.as_str())
    .bind(d.cpf.clone())
    .bind(d.telefone.clone())
    .bind(d.email.clone())
    .bind(d.data_batismo.clone())
    .bind(d.perfil.as_str())
    .bind(d.vinculo.as_str())
    .bind(CONSENTIMENTO_VERSAO)
    .bind(m.consentimento_em.as_str())
    .bind(g.agora)
    .bind(g.agora)
    .bind(g.church_id)
    .bind(d.cpf.clone())
}

fn inserir_saldo(g: Gravacao<'_>, id: Uuid, s: &SaldoImportado) -> Stmt {
    Stmt::new(format!(
        "INSERT INTO lancamentos_financeiros (id, church_id, fundo_id, competencia, tipo, categoria, \
         valor_centavos, descricao, criado_por, created_at) \
         SELECT ?, ?, ?, ?, 'ENTRADA', ?, ?, ?, ?, ? WHERE NOT EXISTS ({SALDO_VIGENTE})"
    ))
    .bind(id)
    .bind(g.church_id)
    .bind(s.fundo_id.as_str())
    .bind(s.competencia.as_str())
    .bind(CATEGORIA_SALDO_INICIAL)
    .bind(s.valor_centavos)
    .bind(s.descricao.as_str())
    .bind(g.user_id)
    .bind(g.agora)
    .bind(g.church_id)
    .bind(s.fundo_id.as_str())
    .bind(s.competencia.as_str())
    .bind(CATEGORIA_SALDO_INICIAL)
}

pub struct SqlImportacaoRepository<'a> {
    pub db: &'a dyn DbPort,
}

impl SqlImportacaoRepository<'_> {
    pub async fn lote(&self, church_id: Uuid, lote: &Lote) -> Result<Option<LoteGravado>, DbError> {
        let result = self.db.query(selecionar_lote(church_id, lote)).await?;
        lote_gravado(Some(&result))
    }

    /// Executa as escritas, o registro do lote e a leitura do resultado numa transação.
    async fn gravar(
        &self,
        g: Gravacao<'_>,
        mut stmts: Vec<Stmt>,
        registro: Stmt,
    ) -> Result<ResultadoLote, DbError> {
        stmts.push(registro);
        stmts.push(selecionar_lote(g.church_id, g.lote));
        let results = self.db.transaction(stmts).await?;
        lote_gravado(results.last())?
            .map(|l| l.resultado)
            .ok_or_else(|| DbError::Protocol("lote sem registro".to_string()))
    }

    pub async fn gravar_membros(
        &self,
        g: Gravacao<'_>,
        membros: &[(Uuid, MembroImportado)],
    ) -> Result<ResultadoLote, DbError> {
        let ids: Vec<Uuid> = membros.iter().map(|(id, _)| *id).collect();
        let stmts = membros
            .iter()
            .map(|(id, m)| inserir_membro(g, *id, m))
            .collect();
        self.gravar(g, stmts, registrar_lote(g, "membros", &ids, false))
            .await
    }

    /// Saldo já informado desfaz o lote inteiro com `DbError::Check`.
    pub async fn gravar_saldos(
        &self,
        g: Gravacao<'_>,
        saldos: &[(Uuid, SaldoImportado)],
    ) -> Result<ResultadoLote, DbError> {
        let ids: Vec<Uuid> = saldos.iter().map(|(id, _)| *id).collect();
        let stmts = saldos
            .iter()
            .map(|(id, s)| inserir_saldo(g, *id, s))
            .collect();
        let registro = registrar_lote(g, "lancamentos_financeiros", &ids, true);
        self.gravar(g, stmts, registro).await
    }

    /// Primeira linha cujo fundo e competência já têm saldo inicial.
    pub async fn linha_com_saldo(
        &self,
        church_id: Uuid,
        saldos: &[SaldoImportado],
    ) -> Result<Option<i64>, DbError> {
        let consultas = saldos
            .iter()
            .map(|s| {
                Stmt::new(SALDO_VIGENTE)
                    .bind(church_id)
                    .bind(s.fundo_id.as_str())
                    .bind(s.competencia.as_str())
                    .bind(CATEGORIA_SALDO_INICIAL)
            })
            .collect();
        let results = self.db.batch(consultas).await?;
        Ok(saldos
            .iter()
            .zip(results)
            .find(|(_, r)| !r.rows.is_empty())
            .map(|(s, _)| s.linha))
    }
}

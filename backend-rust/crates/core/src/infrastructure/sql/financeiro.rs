//! Repositório SQL do financeiro. Toda query filtra por `church_id`; lançamentos só recebem
//! `INSERT` (a imutabilidade e o mês fechado são garantidos por triggers).

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, QueryResult, Row, Stmt};
use crate::domain::financeiro::{
    Compromisso, DadosCompromisso, DadosEstorno, DadosLancamento, Fechamento, FiltroLancamentos,
    Fundo, Lancamento, OfertaPendente, SaldoFundo, TotalCategoria,
};
use crate::domain::shared::AppError;

const INSERIR: &str = "INSERT INTO lancamentos_financeiros (id, church_id, fundo_id, competencia, tipo, \
     categoria, valor_centavos, descricao, membro_id, lancamento_estornado_id, comprovante_key, \
     comprovante_sha256, criado_por, created_at) ";

/// Movimento com o tipo do original de cada estorno (`origem`).
const MOVIMENTO: &str = "lancamentos_financeiros l \
     LEFT JOIN lancamentos_financeiros o ON o.id = l.lancamento_estornado_id AND o.church_id = l.church_id";

/// Valor com sinal: entrada soma, saída subtrai e o estorno inverte o original (design D22).
const SINAL: &str = "CASE WHEN l.tipo = 'ENTRADA' OR o.tipo = 'SAIDA' THEN l.valor_centavos \
     ELSE -l.valor_centavos END";

/// Entradas líquidas de estornos.
const ENTRADA_LIQUIDA: &str = "CASE WHEN l.tipo = 'ENTRADA' THEN l.valor_centavos \
     WHEN o.tipo = 'ENTRADA' THEN -l.valor_centavos ELSE 0 END";

/// Saídas líquidas de estornos.
const SAIDA_LIQUIDA: &str = "CASE WHEN l.tipo = 'SAIDA' THEN l.valor_centavos \
     WHEN o.tipo = 'SAIDA' THEN -l.valor_centavos ELSE 0 END";

fn linhas(results: &[QueryResult], i: usize) -> &[Row] {
    results.get(i).map_or(&[][..], |r| &r.rows)
}

fn inseriu(results: &[QueryResult]) -> bool {
    results.first().is_some_and(|r| r.rows_affected == 1)
}

fn coletar<T>(
    rows: &[Row],
    converter: impl Fn(&Row) -> Result<T, DbError>,
) -> Result<Vec<T>, DbError> {
    rows.iter().map(converter).collect()
}

fn lancamento(row: &Row) -> Result<Lancamento, DbError> {
    Ok(Lancamento {
        id: row.text("id")?,
        competencia: row.text("competencia")?,
        tipo: row.text("tipo")?,
        categoria: row.text("categoria")?,
        descricao: row.text("descricao")?,
        valor_centavos: row.int("valor_centavos")?,
        fundo_id: row.text("fundo_id")?,
        fundo_nome: row.text("fundo_nome")?,
        membro_nome: row.opt_text("membro_nome")?,
        autor_nome: row.text("autor_nome")?,
        created_at: row.text("created_at")?,
        estorno_de: row.opt_text("estorno_de")?,
        tipo_original: row.opt_text("tipo_original")?,
        estornado: row.int("estornado")? == 1,
        tem_comprovante: row.int("tem_comprovante")? == 1,
    })
}

fn compromisso(row: &Row) -> Result<Compromisso, DbError> {
    Ok(Compromisso {
        id: row.text("id")?,
        missionario_nome: row.text("missionario_nome")?,
        campo_missionario: row.text("campo_missionario")?,
        valor_mensal_centavos: row.int("valor_mensal_centavos")?,
        ativo: row.int("ativo")? == 1,
    })
}

fn total_categoria(r: &Row) -> Result<TotalCategoria, DbError> {
    Ok(TotalCategoria {
        tipo: r.text("tipo")?,
        categoria: r.text("categoria")?,
        valor_centavos: r.int("total")?,
    })
}

fn fechamento(row: &Row) -> Result<Fechamento, DbError> {
    Ok(Fechamento {
        competencia: row.text("competencia")?,
        total_entradas_centavos: row.int("total_entradas_centavos")?,
        total_saidas_centavos: row.int("total_saidas_centavos")?,
        repasse_missoes_total_centavos: row.int("repasse_missoes_total_centavos")?,
        complemento_caixa_missoes_centavos: row.int("complemento_caixa_missoes_centavos")?,
        fechado_por_nome: row.text("fechado_por_nome")?,
        fechado_em: row.text("fechado_em")?,
    })
}

fn fechamentos_stmt(church_id: Uuid, competencia: Option<&str>) -> Stmt {
    Stmt::new(
        "SELECT f.competencia, f.total_entradas_centavos, f.total_saidas_centavos, \
         f.repasse_missoes_total_centavos, f.complemento_caixa_missoes_centavos, \
         m.nome_exibicao AS fechado_por_nome, f.fechado_em FROM fechamentos_mensais f \
         JOIN membros m ON m.id = f.fechado_por AND m.church_id = f.church_id \
         WHERE f.church_id = ? AND (? IS NULL OR f.competencia = ?) ORDER BY f.competencia DESC",
    )
    .bind(church_id)
    .bind(competencia)
    .bind(competencia)
}

/// Resultado de um estorno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estorno {
    Gravado,
    Inexistente,
    DeEstorno,
    JaEstornado,
    /// Competência do estorno anterior à do original.
    CompetenciaAnterior,
}

/// Resultado da confirmação de uma oferta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmacao {
    Gravada,
    Inexistente,
    JaConfirmada,
    ValorAlterado,
}

/// Dados de balancete ainda sem os cálculos de domínio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosBalancete {
    pub fundos: Vec<SaldoFundo>,
    pub categorias: Vec<TotalCategoria>,
    pub arrecadado_missoes: i64,
    pub compromissos_ativos: i64,
    pub fechamento: Option<Fechamento>,
}

pub struct SqlFinanceiroRepository<'a> {
    pub db: &'a dyn DbPort,
}

impl SqlFinanceiroRepository<'_> {
    pub async fn fundos(&self, church_id: Uuid) -> Result<Vec<Fundo>, AppError> {
        let stmt = Stmt::new(
            "SELECT id, codigo, nome FROM fundos WHERE church_id = ? AND ativo = 1 \
             ORDER BY codigo <> 'GERAL', nome",
        )
        .bind(church_id);
        let result = self.db.query(stmt).await?;
        Ok(coletar(&result.rows, |r| {
            Ok(Fundo {
                id: r.text("id")?,
                codigo: r.text("codigo")?,
                nome: r.text("nome")?,
            })
        })?)
    }

    /// `false`: fundo ou contribuinte não pertencem à igreja.
    pub async fn lancar(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosLancamento,
        autor: Uuid,
        agora: &str,
    ) -> Result<bool, AppError> {
        let anexo = dados.anexo.as_ref();
        let membro = dados.membro_id.map(|m| m.to_string());
        let stmt = Stmt::new(format!(
            "{INSERIR} SELECT ?, f.church_id, f.id, ?, ?, ?, ?, ?, ?, NULL, ?, ?, ?, ? FROM fundos f \
             WHERE f.id = ? AND f.church_id = ? AND f.ativo = 1 AND (? IS NULL OR EXISTS \
             (SELECT 1 FROM membros WHERE id = ? AND church_id = f.church_id))"
        ))
        .bind(id)
        .bind(dados.competencia.as_str())
        .bind(dados.tipo)
        .bind(dados.categoria.as_str())
        .bind(dados.valor_centavos)
        .bind(dados.descricao.as_str())
        .bind(membro.clone())
        .bind(anexo.map(|a| a.key.as_str()))
        .bind(anexo.map(|a| a.sha256.as_str()))
        .bind(autor)
        .bind(agora)
        .bind(dados.fundo_id)
        .bind(church_id)
        .bind(membro.clone())
        .bind(membro);
        Ok(self.db.query(stmt).await?.rows_affected == 1)
    }

    /// Cópia do original com sinal inverso, somente se ele ainda não foi estornado.
    pub async fn estornar(
        &self,
        church_id: Uuid,
        original: Uuid,
        id: Uuid,
        dados: &DadosEstorno,
        autor: Uuid,
        agora: &str,
    ) -> Result<Estorno, AppError> {
        let inserir = Stmt::new(format!(
            "{INSERIR} SELECT ?, o.church_id, o.fundo_id, ?, 'ESTORNO', o.categoria, o.valor_centavos, \
             ?, o.membro_id, o.id, NULL, NULL, ?, ? FROM lancamentos_financeiros o \
             WHERE o.id = ? AND o.church_id = ? AND o.tipo <> 'ESTORNO' AND o.competencia <= ? AND NOT EXISTS \
             (SELECT 1 FROM lancamentos_financeiros e WHERE e.lancamento_estornado_id = o.id)"
        ))
        .bind(id)
        .bind(dados.competencia.as_str())
        .bind(dados.justificativa.as_str())
        .bind(autor)
        .bind(agora)
        .bind(original)
        .bind(church_id)
        .bind(dados.competencia.as_str());
        let origem = Stmt::new(
            "SELECT tipo, competencia FROM lancamentos_financeiros WHERE id = ? AND church_id = ?",
        )
        .bind(original)
        .bind(church_id);
        let results = self.db.transaction(vec![inserir, origem]).await?;
        if inseriu(&results) {
            return Ok(Estorno::Gravado);
        }
        Ok(match linhas(&results, 1).first() {
            None => Estorno::Inexistente,
            Some(row) if row.text("tipo")? == "ESTORNO" => Estorno::DeEstorno,
            Some(row) if row.text("competencia")?.as_str() > dados.competencia.as_str() => {
                Estorno::CompetenciaAnterior
            }
            Some(_) => Estorno::JaEstornado,
        })
    }

    pub async fn lancamentos(
        &self,
        church_id: Uuid,
        filtro: &FiltroLancamentos,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Lancamento>, i64), AppError> {
        let onde = "WHERE l.church_id = ? AND l.competencia = ? AND (? IS NULL OR l.fundo_id = ?) \
                    AND (? IS NULL OR l.tipo = ?)";
        let filtrar = |sql: String| {
            Stmt::new(sql)
                .bind(church_id)
                .bind(filtro.competencia.as_str())
                .bind(filtro.fundo_id.clone())
                .bind(filtro.fundo_id.clone())
                .bind(filtro.tipo.clone())
                .bind(filtro.tipo.clone())
        };
        let total = filtrar(format!(
            "SELECT COUNT(*) AS total FROM lancamentos_financeiros l {onde}"
        ));
        let pagina = filtrar(format!(
            "SELECT l.id, l.competencia, l.tipo, l.categoria, l.descricao, l.valor_centavos, \
             l.fundo_id, f.nome AS fundo_nome, m.nome_exibicao AS membro_nome, \
             a.nome_exibicao AS autor_nome, l.created_at, l.lancamento_estornado_id AS estorno_de, \
             o.tipo AS tipo_original, EXISTS (SELECT 1 FROM lancamentos_financeiros e \
               WHERE e.lancamento_estornado_id = l.id) AS estornado, \
             l.comprovante_key IS NOT NULL AS tem_comprovante FROM {MOVIMENTO} \
             JOIN fundos f ON f.id = l.fundo_id JOIN membros a ON a.id = l.criado_por \
             LEFT JOIN membros m ON m.id = l.membro_id {onde} \
             ORDER BY l.created_at DESC, l.id DESC LIMIT ? OFFSET ?"
        ))
        .bind(limite)
        .bind(offset);
        let results = self.db.batch(vec![total, pagina]).await?;
        let total = match linhas(&results, 0).first() {
            Some(row) => row.int("total")?,
            None => 0,
        };
        Ok((coletar(linhas(&results, 1), lancamento)?, total))
    }

    /// Chave do comprovante; `None` quando o lançamento não existe na igreja.
    pub async fn comprovante(
        &self,
        church_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Option<String>>, AppError> {
        let stmt = Stmt::new(
            "SELECT comprovante_key FROM lancamentos_financeiros WHERE id = ? AND church_id = ?",
        )
        .bind(id)
        .bind(church_id);
        let result = self.db.query(stmt).await?;
        Ok(match result.rows.first() {
            Some(row) => Some(row.opt_text("comprovante_key")?),
            None => None,
        })
    }

    /// Chaves de comprovante usadas por algum lançamento da igreja.
    pub async fn comprovantes_usados(&self, church_id: Uuid) -> Result<Vec<String>, AppError> {
        let stmt = Stmt::new(
            "SELECT comprovante_key FROM lancamentos_financeiros \
             WHERE church_id = ? AND comprovante_key IS NOT NULL",
        )
        .bind(church_id);
        let result = self.db.query(stmt).await?;
        Ok(coletar(&result.rows, |r| r.text("comprovante_key"))?)
    }

    /// Ativos primeiro.
    pub async fn compromissos(&self, church_id: Uuid) -> Result<Vec<Compromisso>, AppError> {
        let stmt = Stmt::new(
            "SELECT id, missionario_nome, campo_missionario, valor_mensal_centavos, ativo \
             FROM compromissos_missionarios WHERE church_id = ? \
             ORDER BY ativo DESC, missionario_nome COLLATE NOCASE, id",
        )
        .bind(church_id);
        let result = self.db.query(stmt).await?;
        Ok(coletar(&result.rows, compromisso)?)
    }

    pub async fn criar_compromisso(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosCompromisso,
        agora: &str,
    ) -> Result<(), AppError> {
        let stmt = Stmt::new(
            "INSERT INTO compromissos_missionarios (id, church_id, missionario_nome, \
             campo_missionario, valor_mensal_centavos, ativo, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(church_id)
        .bind(dados.missionario_nome.as_str())
        .bind(dados.campo_missionario.as_str())
        .bind(dados.valor_mensal_centavos)
        .bind(dados.ativo)
        .bind(agora);
        self.db.query(stmt).await?;
        Ok(())
    }

    /// `false`: compromisso inexistente.
    pub async fn atualizar_compromisso(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosCompromisso,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(
            "UPDATE compromissos_missionarios SET missionario_nome = ?, campo_missionario = ?, \
             valor_mensal_centavos = ?, ativo = ? WHERE id = ? AND church_id = ?",
        )
        .bind(dados.missionario_nome.as_str())
        .bind(dados.campo_missionario.as_str())
        .bind(dados.valor_mensal_centavos)
        .bind(dados.ativo)
        .bind(id)
        .bind(church_id);
        Ok(self.db.query(stmt).await?.rows_affected == 1)
    }

    pub async fn ofertas_pendentes(
        &self,
        church_id: Uuid,
    ) -> Result<Vec<OfertaPendente>, AppError> {
        let stmt = Stmt::new(
            "SELECT p.id, c.nome AS classe, h.data_aula, p.valor_centavos FROM ofertas_ebd_pendentes p \
             JOIN ebd_chamadas h ON h.id = p.chamada_id AND h.church_id = p.church_id \
             JOIN ebd_classes c ON c.id = h.classe_id AND c.church_id = h.church_id \
             WHERE p.church_id = ? AND p.status = 'PENDENTE' ORDER BY h.data_aula, c.nome, p.id",
        )
        .bind(church_id);
        let result = self.db.query(stmt).await?;
        Ok(coletar(&result.rows, |r| {
            Ok(OfertaPendente {
                id: r.text("id")?,
                classe: r.text("classe")?,
                data_aula: r.text("data_aula")?,
                valor_centavos: r.int("valor_centavos")?,
            })
        })?)
    }

    /// Lançamento no fundo `GERAL` e marcação da oferta, na mesma transação.
    #[allow(clippy::too_many_arguments)]
    pub async fn confirmar_oferta(
        &self,
        church_id: Uuid,
        oferta: Uuid,
        lancamento_id: Uuid,
        competencia: &str,
        valor_centavos: i64,
        autor: Uuid,
        agora: &str,
    ) -> Result<Confirmacao, AppError> {
        let inserir = Stmt::new(format!(
            "{INSERIR} SELECT ?, p.church_id, f.id, ?, 'ENTRADA', 'OFERTA_EBD', p.valor_centavos, \
             'Oferta EBD - ' || c.nome || ' - ' || substr(h.data_aula, 9, 2) || '/' || \
             substr(h.data_aula, 6, 2) || '/' || substr(h.data_aula, 1, 4), \
             NULL, NULL, NULL, NULL, ?, ? FROM ofertas_ebd_pendentes p \
             JOIN fundos f ON f.church_id = p.church_id AND f.codigo = 'GERAL' \
             JOIN ebd_chamadas h ON h.id = p.chamada_id AND h.church_id = p.church_id \
             JOIN ebd_classes c ON c.id = h.classe_id AND c.church_id = h.church_id \
             WHERE p.id = ? AND p.church_id = ? AND p.status = 'PENDENTE' AND p.valor_centavos = ?"
        ))
        .bind(lancamento_id)
        .bind(competencia)
        .bind(autor)
        .bind(agora)
        .bind(oferta)
        .bind(church_id)
        .bind(valor_centavos);
        let marcar = Stmt::new(
            "UPDATE ofertas_ebd_pendentes SET status = 'CONFIRMADA', lancamento_id = ?, \
             confirmado_por = ?, confirmado_em = ? WHERE id = ? AND church_id = ? AND status = 'PENDENTE' \
             AND EXISTS (SELECT 1 FROM lancamentos_financeiros WHERE id = ? AND church_id = ?)",
        )
        .bind(lancamento_id)
        .bind(autor)
        .bind(agora)
        .bind(oferta)
        .bind(church_id)
        .bind(lancamento_id)
        .bind(church_id);
        let situacao =
            Stmt::new("SELECT status FROM ofertas_ebd_pendentes WHERE id = ? AND church_id = ?")
                .bind(oferta)
                .bind(church_id);
        let results = self.db.transaction(vec![inserir, marcar, situacao]).await?;
        if inseriu(&results) {
            return Ok(Confirmacao::Gravada);
        }
        Ok(match linhas(&results, 2).first() {
            None => Confirmacao::Inexistente,
            Some(row) if row.text("status")? == "PENDENTE" => Confirmacao::ValorAlterado,
            Some(_) => Confirmacao::JaConfirmada,
        })
    }

    pub async fn fechamentos(&self, church_id: Uuid) -> Result<Vec<Fechamento>, AppError> {
        let result = self.db.query(fechamentos_stmt(church_id, None)).await?;
        Ok(coletar(&result.rows, fechamento)?)
    }

    /// Totais calculados pelo banco no próprio `INSERT`, sem corrida com novos lançamentos.
    /// `false`: a competência já estava fechada.
    pub async fn fechar(
        &self,
        church_id: Uuid,
        competencia: &str,
        autor: Uuid,
        agora: &str,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(format!(
            "WITH p (church_id, competencia) AS (VALUES (?, ?)), \
             t AS (SELECT COALESCE(SUM({ENTRADA_LIQUIDA}), 0) AS entradas, \
               COALESCE(SUM({SAIDA_LIQUIDA}), 0) AS saidas, \
               COALESCE(SUM(CASE WHEN f.compoe_base_missoes = 1 AND l.categoria <> 'SALDO_INICIAL' \
                 THEN {ENTRADA_LIQUIDA} ELSE 0 END), 0) AS missoes \
               FROM p JOIN {MOVIMENTO} JOIN fundos f ON f.id = l.fundo_id \
               WHERE l.church_id = p.church_id AND l.competencia = p.competencia), \
             c AS (SELECT COALESCE(SUM(valor_mensal_centavos), 0) AS total \
               FROM compromissos_missionarios, p \
               WHERE compromissos_missionarios.church_id = p.church_id AND ativo = 1) \
             INSERT INTO fechamentos_mensais (church_id, competencia, total_entradas_centavos, \
               total_saidas_centavos, repasse_missoes_total_centavos, \
               complemento_caixa_missoes_centavos, fechado_por, fechado_em) \
             SELECT p.church_id, p.competencia, t.entradas, t.saidas, c.total, \
               MAX(0, c.total - t.missoes), ?, ? FROM p, t, c WHERE true \
             ON CONFLICT (church_id, competencia) DO NOTHING"
        ))
        .bind(church_id)
        .bind(competencia)
        .bind(autor)
        .bind(agora);
        Ok(self.db.query(stmt).await?.rows_affected == 1)
    }

    pub async fn balancete(
        &self,
        church_id: Uuid,
        competencia: &str,
    ) -> Result<DadosBalancete, AppError> {
        let no_mes = |expressao: &str| {
            format!(
                "COALESCE(SUM(CASE WHEN l.competencia = p.competencia THEN {expressao} ELSE 0 END), 0)"
            )
        };
        let fundos = Stmt::new(format!(
            "WITH p (church_id, competencia) AS (VALUES (?, ?)) \
             SELECT f.id AS fundo_id, f.codigo, f.nome, f.compoe_base_missoes, \
             COALESCE(SUM(CASE WHEN l.competencia < p.competencia THEN {SINAL} ELSE 0 END), 0) AS anterior, \
             {} AS entradas, {} AS saidas, {} AS estornos, {} AS missoes \
             FROM p JOIN fundos f ON f.church_id = p.church_id \
             LEFT JOIN ({MOVIMENTO}) ON l.fundo_id = f.id AND l.church_id = f.church_id \
               AND l.competencia <= p.competencia \
             GROUP BY f.id ORDER BY f.codigo <> 'GERAL', f.nome",
            no_mes("CASE WHEN l.tipo = 'ENTRADA' THEN l.valor_centavos ELSE 0 END"),
            no_mes("CASE WHEN l.tipo = 'SAIDA' THEN l.valor_centavos ELSE 0 END"),
            no_mes(&format!("CASE WHEN l.tipo = 'ESTORNO' THEN {SINAL} ELSE 0 END")),
            no_mes(&format!(
                "CASE WHEN l.categoria <> 'SALDO_INICIAL' THEN {ENTRADA_LIQUIDA} ELSE 0 END"
            )),
        ))
        .bind(church_id)
        .bind(competencia);
        let categorias = Stmt::new(format!(
            "SELECT COALESCE(o.tipo, l.tipo) AS tipo, l.categoria, \
             SUM(CASE WHEN l.tipo = 'ESTORNO' THEN -l.valor_centavos ELSE l.valor_centavos END) AS total \
             FROM {MOVIMENTO} WHERE l.church_id = ? AND l.competencia = ? \
             GROUP BY 1, 2 HAVING total <> 0 ORDER BY 1, 2"
        ))
        .bind(church_id)
        .bind(competencia);
        let compromissos = Stmt::new(
            "SELECT COALESCE(SUM(valor_mensal_centavos), 0) AS total FROM compromissos_missionarios \
             WHERE church_id = ? AND ativo = 1",
        )
        .bind(church_id);
        let results = self
            .db
            .batch(vec![
                fundos,
                categorias,
                compromissos,
                fechamentos_stmt(church_id, Some(competencia)),
            ])
            .await?;

        let mut arrecadado_missoes = 0;
        let mut saldos = Vec::new();
        for row in linhas(&results, 0) {
            let anterior = row.int("anterior")?;
            let (entradas, saidas) = (row.int("entradas")?, row.int("saidas")?);
            let estornos = row.int("estornos")?;
            if row.int("compoe_base_missoes")? == 1 {
                arrecadado_missoes += row.int("missoes")?;
            }
            saldos.push(SaldoFundo {
                fundo_id: row.text("fundo_id")?,
                codigo: row.text("codigo")?,
                nome: row.text("nome")?,
                saldo_anterior_centavos: anterior,
                entradas_centavos: entradas,
                saidas_centavos: saidas,
                estornos_centavos: estornos,
                saldo_final_centavos: anterior + entradas - saidas + estornos,
            });
        }
        let categorias = coletar(linhas(&results, 1), total_categoria)?;
        let compromissos_ativos = match linhas(&results, 2).first() {
            Some(row) => row.int("total")?,
            None => 0,
        };
        Ok(DadosBalancete {
            fundos: saldos,
            categorias,
            arrecadado_missoes,
            compromissos_ativos,
            fechamento: linhas(&results, 3).first().map(fechamento).transpose()?,
        })
    }
}

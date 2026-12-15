//! Repositório SQL de escalas. Toda query filtra por `church_id`. O bloqueio de conflito é
//! uma condição da própria escrita, por isso duas escalações concorrentes não passam.

use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, DbValue, QueryResult, Row, Stmt};
use crate::domain::escalas::{
    Candidato, Conflito, Culto, DadosCulto, DadosItem, Filtro, Item, Ministerio, Papel, Vinculado,
};
use crate::domain::shared::AppError;

/// `o` se sobrepõe a `c` (mesma data e intervalos `[inicio, fim)`).
const SOBREPOE: &str = "o.data_culto = c.data_culto AND o.horario_inicio < c.horario_fim \
     AND c.horario_inicio < o.horario_fim";

/// Membro ativo da igreja, com dois parâmetros: `id` e `church_id`.
const MEMBRO_ATIVO: &str =
    "EXISTS (SELECT 1 FROM membros WHERE id = ? AND church_id = ? AND ativo = 1)";

/// Dados do item necessários para autorizar e alterar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemGravado {
    pub culto_id: String,
    pub ministerio: String,
    pub funcao: String,
    pub membro_id: String,
    pub confirmado: bool,
}

fn linhas(results: &[QueryResult], i: usize) -> &[Row] {
    results.get(i).map_or(&[][..], |r| &r.rows)
}

fn afetou(results: &[QueryResult]) -> bool {
    results.first().is_some_and(|r| r.rows_affected == 1)
}

fn conflito(results: &[QueryResult]) -> Result<Option<Conflito>, DbError> {
    linhas(results, 1)
        .first()
        .map(|r| {
            Ok(Conflito {
                pessoa: r.text("pessoa")?,
                culto: r.text("culto")?,
                ministerio: r.text("ministerio")?,
                horario_inicio: r.text("horario_inicio")?,
                horario_fim: r.text("horario_fim")?,
            })
        })
        .transpose()
}

/// Outro item do membro que se sobrepõe ao culto `c`, ignorando o item `proprio`.
fn item_conflitante(church_id: Uuid, culto_id: &str, membro_id: Uuid, proprio: Uuid) -> Stmt {
    Stmt::new(format!(
        "SELECT m.nome_exibicao AS pessoa, o.titulo AS culto, e.ministerio, o.horario_inicio, o.horario_fim \
         FROM escalas_itens e \
         JOIN cultos o ON o.id = e.culto_id AND o.church_id = e.church_id \
         JOIN cultos c ON c.id = ? AND c.church_id = e.church_id \
         JOIN membros m ON m.id = e.membro_id AND m.church_id = e.church_id \
         WHERE e.church_id = ? AND e.membro_id = ? AND e.id <> ? AND {SOBREPOE} LIMIT 1"
    ))
    .bind(culto_id)
    .bind(church_id)
    .bind(membro_id)
    .bind(proprio)
}

/// Resultado de uma escrita sujeita à regra de conflito.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Escrita {
    Gravada,
    Conflito(Conflito),
    /// Nada mudou e não há conflito: registro inexistente ou pessoa inativa.
    Recusada,
}

fn escrita(results: &[QueryResult]) -> Result<Escrita, AppError> {
    if afetou(results) {
        return Ok(Escrita::Gravada);
    }
    Ok(conflito(results)?.map_or(Escrita::Recusada, Escrita::Conflito))
}

pub struct SqlEscalaRepository<'a> {
    pub db: &'a dyn DbPort,
}

impl SqlEscalaRepository<'_> {
    /// Cultos do filtro com os itens, em ordem cronológica (inversa para os anteriores),
    /// e o total sem paginação.
    pub async fn cultos(
        &self,
        church_id: Uuid,
        filtro: Filtro<'_>,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Culto>, i64), AppError> {
        let (onde, valor, sentido): (&str, DbValue, &str) = match filtro {
            Filtro::Um(id) => ("id = ?", id.into(), "ASC"),
            Filtro::Desde(data) => ("data_culto >= ?", data.into(), "ASC"),
            Filtro::Antes(data) => ("data_culto < ?", data.into(), "DESC"),
        };
        let ordem = format!("data_culto {sentido}, horario_inicio {sentido}, id");
        let filtrado = |sql: String| Stmt::new(sql).bind(church_id).bind(valor.clone());
        let pagina = |sql: String| filtrado(sql).bind(limite).bind(offset);
        let total = filtrado(format!(
            "SELECT COUNT(*) AS total FROM cultos WHERE church_id = ? AND {onde}"
        ));
        let cultos = pagina(format!(
            "SELECT id, titulo, data_culto, horario_inicio, horario_fim FROM cultos \
             WHERE church_id = ? AND {onde} ORDER BY {ordem} LIMIT ? OFFSET ?"
        ));
        let itens = pagina(format!(
            "SELECT e.id, e.culto_id, e.ministerio, e.funcao, e.membro_id, m.nome_exibicao AS nome, \
             e.confirmado FROM escalas_itens e \
             JOIN membros m ON m.id = e.membro_id AND m.church_id = e.church_id \
             WHERE e.culto_id IN (SELECT id FROM cultos WHERE church_id = ? AND {onde} \
               ORDER BY {ordem} LIMIT ? OFFSET ?) \
             ORDER BY e.ministerio COLLATE NOCASE, e.funcao COLLATE NOCASE, m.nome_exibicao, e.id"
        ));
        let results = self.db.batch(vec![total, cultos, itens]).await?;
        let total = match linhas(&results, 0).first() {
            Some(row) => row.int("total")?,
            None => 0,
        };
        let mut lista = linhas(&results, 1)
            .iter()
            .map(|r| {
                Ok(Culto {
                    id: r.text("id")?,
                    titulo: r.text("titulo")?,
                    data_culto: r.text("data_culto")?,
                    horario_inicio: r.text("horario_inicio")?,
                    horario_fim: r.text("horario_fim")?,
                    itens: Vec::new(),
                })
            })
            .collect::<Result<Vec<_>, DbError>>()?;
        for r in linhas(&results, 2) {
            let culto_id = r.text("culto_id")?;
            if let Some(culto) = lista.iter_mut().find(|c| c.id == culto_id) {
                culto.itens.push(Item {
                    id: r.text("id")?,
                    ministerio: r.text("ministerio")?,
                    funcao: r.text("funcao")?,
                    membro_id: r.text("membro_id")?,
                    nome: r.text("nome")?,
                    confirmado: r.int("confirmado")? == 1,
                });
            }
        }
        Ok((lista, total))
    }

    pub async fn criar_culto(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosCulto,
        agora: &str,
    ) -> Result<(), AppError> {
        let stmt = Stmt::new(
            "INSERT INTO cultos (id, church_id, titulo, data_culto, horario_inicio, horario_fim, created_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(church_id)
        .bind(dados.titulo.as_str())
        .bind(dados.data_culto.as_str())
        .bind(dados.horario_inicio.as_str())
        .bind(dados.horario_fim.as_str())
        .bind(agora);
        self.db.query(stmt).await?;
        Ok(())
    }

    /// Recusa o novo horário quando um escalado ficaria em dois cultos ao mesmo tempo.
    pub async fn atualizar_culto(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosCulto,
    ) -> Result<Escrita, AppError> {
        let choque = "FROM escalas_itens mine \
             JOIN escalas_itens outro ON outro.church_id = mine.church_id \
               AND outro.membro_id = mine.membro_id AND outro.culto_id <> mine.culto_id \
             JOIN cultos o ON o.id = outro.culto_id AND o.church_id = outro.church_id \
             JOIN membros m ON m.id = mine.membro_id AND m.church_id = mine.church_id \
             WHERE mine.church_id = ? AND mine.culto_id = ? AND o.data_culto = ? \
               AND o.horario_inicio < ? AND ? < o.horario_fim";
        let com_choque = |stmt: Stmt| {
            stmt.bind(church_id)
                .bind(id)
                .bind(dados.data_culto.as_str())
                .bind(dados.horario_fim.as_str())
                .bind(dados.horario_inicio.as_str())
        };
        let atualizar = Stmt::new(format!(
            "UPDATE cultos SET titulo = ?, data_culto = ?, horario_inicio = ?, horario_fim = ? \
             WHERE id = ? AND church_id = ? AND NOT EXISTS (SELECT 1 {choque})"
        ))
        .bind(dados.titulo.as_str())
        .bind(dados.data_culto.as_str())
        .bind(dados.horario_inicio.as_str())
        .bind(dados.horario_fim.as_str())
        .bind(id)
        .bind(church_id);
        let detalhe = Stmt::new(format!(
            "SELECT m.nome_exibicao AS pessoa, o.titulo AS culto, outro.ministerio, o.horario_inicio, \
             o.horario_fim {choque} LIMIT 1"
        ));
        let stmts = vec![com_choque(atualizar), com_choque(detalhe)];
        escrita(&self.db.transaction(stmts).await?)
    }

    /// `false`: não excluiu porque o culto não existe ou tem escala.
    pub async fn excluir_culto(&self, church_id: Uuid, id: Uuid) -> Result<bool, AppError> {
        let stmt = Stmt::new(
            "DELETE FROM cultos WHERE id = ? AND church_id = ? AND NOT EXISTS \
             (SELECT 1 FROM escalas_itens e WHERE e.church_id = cultos.church_id AND e.culto_id = cultos.id)",
        )
        .bind(id)
        .bind(church_id);
        Ok(self.db.query(stmt).await?.rows_affected == 1)
    }

    pub async fn existe_culto(&self, church_id: Uuid, id: Uuid) -> Result<bool, AppError> {
        let stmt = Stmt::new("SELECT id FROM cultos WHERE id = ? AND church_id = ?")
            .bind(id)
            .bind(church_id);
        Ok(!self.db.query(stmt).await?.rows.is_empty())
    }

    pub async fn inserir_item(
        &self,
        church_id: Uuid,
        culto_id: Uuid,
        id: Uuid,
        dados: &DadosItem,
        agora: &str,
    ) -> Result<Escrita, AppError> {
        let inserir = Stmt::new(format!(
            "INSERT INTO escalas_itens (id, church_id, culto_id, ministerio, funcao, membro_id, confirmado, \
             created_at, updated_at) SELECT ?, c.church_id, c.id, ?, ?, ?, 0, ?, ? FROM cultos c \
             WHERE c.id = ? AND c.church_id = ? AND {MEMBRO_ATIVO} AND NOT EXISTS \
             (SELECT 1 FROM escalas_itens e JOIN cultos o ON o.id = e.culto_id AND o.church_id = e.church_id \
              WHERE e.church_id = c.church_id AND e.membro_id = ? AND {SOBREPOE})"
        ))
        .bind(id)
        .bind(dados.ministerio.as_str())
        .bind(dados.funcao.as_str())
        .bind(dados.membro_id)
        .bind(agora)
        .bind(agora)
        .bind(culto_id)
        .bind(church_id)
        .bind(dados.membro_id)
        .bind(church_id)
        .bind(dados.membro_id);
        let detalhe = item_conflitante(church_id, &culto_id.to_string(), dados.membro_id, id);
        escrita(&self.db.transaction(vec![inserir, detalhe]).await?)
    }

    pub async fn item(&self, church_id: Uuid, id: Uuid) -> Result<Option<ItemGravado>, AppError> {
        let stmt = Stmt::new(
            "SELECT culto_id, ministerio, funcao, membro_id, confirmado FROM escalas_itens \
             WHERE id = ? AND church_id = ?",
        )
        .bind(id)
        .bind(church_id);
        let result = self.db.query(stmt).await?;
        let item = result
            .rows
            .first()
            .map(|r| {
                Ok::<_, DbError>(ItemGravado {
                    culto_id: r.text("culto_id")?,
                    ministerio: r.text("ministerio")?,
                    funcao: r.text("funcao")?,
                    membro_id: r.text("membro_id")?,
                    confirmado: r.int("confirmado")? == 1,
                })
            })
            .transpose()?;
        Ok(item)
    }

    pub async fn atualizar_item(
        &self,
        church_id: Uuid,
        id: Uuid,
        item: &ItemGravado,
        agora: &str,
    ) -> Result<(), AppError> {
        let stmt = Stmt::new(
            "UPDATE escalas_itens SET ministerio = ?, funcao = ?, confirmado = ?, updated_at = ? \
             WHERE id = ? AND church_id = ?",
        )
        .bind(item.ministerio.as_str())
        .bind(item.funcao.as_str())
        .bind(item.confirmado)
        .bind(agora)
        .bind(id)
        .bind(church_id);
        self.db.query(stmt).await?;
        Ok(())
    }

    /// Troca a pessoa e volta o item para "a confirmar".
    pub async fn substituir(
        &self,
        church_id: Uuid,
        id: Uuid,
        culto_id: &str,
        membro_id: Uuid,
        agora: &str,
    ) -> Result<Escrita, AppError> {
        let trocar = Stmt::new(format!(
            "UPDATE escalas_itens SET membro_id = ?, confirmado = 0, updated_at = ? \
             WHERE id = ? AND church_id = ? AND {MEMBRO_ATIVO} AND NOT EXISTS \
             (SELECT 1 FROM escalas_itens e JOIN cultos o ON o.id = e.culto_id AND o.church_id = e.church_id \
              JOIN cultos c ON c.church_id = e.church_id \
              WHERE c.id = escalas_itens.culto_id AND e.church_id = escalas_itens.church_id \
                AND e.membro_id = ? AND e.id <> escalas_itens.id AND {SOBREPOE})"
        ))
        .bind(membro_id)
        .bind(agora)
        .bind(id)
        .bind(church_id)
        .bind(membro_id)
        .bind(church_id)
        .bind(membro_id);
        let detalhe = item_conflitante(church_id, culto_id, membro_id, id);
        escrita(&self.db.transaction(vec![trocar, detalhe]).await?)
    }

    pub async fn remover_item(&self, church_id: Uuid, id: Uuid) -> Result<(), AppError> {
        let stmt = Stmt::new("DELETE FROM escalas_itens WHERE id = ? AND church_id = ?")
            .bind(id)
            .bind(church_id);
        self.db.query(stmt).await?;
        Ok(())
    }

    pub async fn lidera(
        &self,
        church_id: Uuid,
        ministerio: &str,
        membro_id: Uuid,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(
            "SELECT membro_id FROM ministerio_lideres \
             WHERE church_id = ? AND ministerio = ? COLLATE NOCASE AND membro_id = ?",
        )
        .bind(church_id)
        .bind(ministerio)
        .bind(membro_id);
        Ok(!self.db.query(stmt).await?.rows.is_empty())
    }

    /// Candidatos do culto. `somente`: líder, restrito a si e à própria equipe.
    pub async fn candidatos(
        &self,
        church_id: Uuid,
        culto_id: Uuid,
        ministerio: &str,
        somente: Option<Uuid>,
    ) -> Result<(Vec<Candidato>, Vec<Ocupacao>), AppError> {
        let equipe = "EXISTS (SELECT 1 FROM ministerio_membros t WHERE t.church_id = m.church_id \
             AND t.ministerio = ? COLLATE NOCASE AND t.membro_id = m.id)";
        let somente = somente.map(|id| id.to_string());
        let pessoas = Stmt::new(format!(
            "SELECT m.id AS membro_id, m.nome_completo AS nome, {equipe} AS equipe FROM membros m \
             WHERE m.church_id = ? AND m.ativo = 1 AND (? IS NULL OR m.id = ? OR {equipe}) \
             ORDER BY equipe DESC, m.nome_completo COLLATE NOCASE, m.id"
        ))
        .bind(ministerio)
        .bind(church_id)
        .bind(somente.clone())
        .bind(somente)
        .bind(ministerio);
        let ocupacoes = Stmt::new(
            "SELECT e.membro_id, e.ministerio, o.horario_inicio, o.horario_fim FROM escalas_itens e \
             JOIN cultos o ON o.id = e.culto_id AND o.church_id = e.church_id \
             JOIN cultos c ON c.church_id = o.church_id AND c.data_culto = o.data_culto \
             WHERE c.church_id = ? AND c.id = ?",
        )
        .bind(church_id)
        .bind(culto_id);
        let results = self.db.batch(vec![pessoas, ocupacoes]).await?;
        let pessoas = linhas(&results, 0)
            .iter()
            .map(|r| {
                Ok(Candidato {
                    membro_id: r.text("membro_id")?,
                    nome: r.text("nome")?,
                    equipe: r.int("equipe")? == 1,
                    ocupado: None,
                })
            })
            .collect::<Result<_, DbError>>()?;
        let ocupacoes = linhas(&results, 1)
            .iter()
            .map(|r| {
                Ok(Ocupacao {
                    membro_id: r.text("membro_id")?,
                    ministerio: r.text("ministerio")?,
                    horario_inicio: r.text("horario_inicio")?,
                    horario_fim: r.text("horario_fim")?,
                })
            })
            .collect::<Result<_, DbError>>()?;
        Ok((pessoas, ocupacoes))
    }

    /// `lider`: somente os ministérios liderados por ele. Sem ele, todos os conhecidos.
    pub async fn ministerios(
        &self,
        church_id: Uuid,
        lider: Option<Uuid>,
    ) -> Result<Vec<Ministerio>, AppError> {
        let lider = lider.map(|id| id.to_string());
        let stmt = Stmt::new(
            "SELECT v.ministerio, v.papel, v.membro_id, m.nome_exibicao AS nome FROM (\
               SELECT church_id, ministerio, membro_id, 'lideres' AS papel FROM ministerio_lideres \
               UNION ALL SELECT church_id, ministerio, membro_id, 'membros' FROM ministerio_membros \
               UNION ALL SELECT church_id, ministerio, NULL, NULL FROM escalas_itens) v \
             LEFT JOIN membros m ON m.id = v.membro_id AND m.church_id = v.church_id \
             WHERE v.church_id = ? AND (? IS NULL OR EXISTS (SELECT 1 FROM ministerio_lideres l \
               WHERE l.church_id = v.church_id AND l.ministerio = v.ministerio COLLATE NOCASE \
               AND l.membro_id = ?)) \
             ORDER BY v.ministerio COLLATE NOCASE, m.nome_exibicao, v.membro_id",
        )
        .bind(church_id)
        .bind(lider.clone())
        .bind(lider);
        let result = self.db.query(stmt).await?;
        let mut lista: Vec<Ministerio> = Vec::new();
        for r in &result.rows {
            let nome = r.text("ministerio")?;
            if !lista
                .last()
                .is_some_and(|m| m.nome.to_lowercase() == nome.to_lowercase())
            {
                lista.push(Ministerio {
                    nome,
                    ..Ministerio::default()
                });
            }
            let Some(papel) = r.opt_text("papel")?.as_deref().and_then(Papel::parse) else {
                continue;
            };
            let pessoa = Vinculado {
                membro_id: r.text("membro_id")?,
                nome: r.text("nome")?,
            };
            // A linha atual sempre pertence ao último ministério da lista.
            let ultimo = lista.len() - 1;
            match papel {
                Papel::Lider => lista[ultimo].lideres.push(pessoa),
                Papel::Equipe => lista[ultimo].membros.push(pessoa),
            }
        }
        Ok(lista)
    }

    /// `false`: a pessoa não é um membro ativo. Vínculo repetido é sucesso.
    pub async fn vincular(
        &self,
        church_id: Uuid,
        ministerio: &str,
        papel: Papel,
        membro_id: Uuid,
        agora: &str,
    ) -> Result<bool, AppError> {
        let tabela = papel.tabela();
        let inserir = Stmt::new(format!(
            "INSERT OR IGNORE INTO {tabela} (church_id, ministerio, membro_id, created_at) \
             SELECT ?, ?, ?, ? WHERE {MEMBRO_ATIVO}"
        ))
        .bind(church_id)
        .bind(ministerio)
        .bind(membro_id)
        .bind(agora)
        .bind(membro_id)
        .bind(church_id);
        let vinculado = Stmt::new(format!(
            "SELECT membro_id FROM {tabela} WHERE church_id = ? AND ministerio = ? AND membro_id = ?"
        ))
        .bind(church_id)
        .bind(ministerio)
        .bind(membro_id);
        let results = self.db.transaction(vec![inserir, vinculado]).await?;
        Ok(!linhas(&results, 1).is_empty())
    }

    pub async fn desvincular(
        &self,
        church_id: Uuid,
        ministerio: &str,
        papel: Papel,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        let stmt = Stmt::new(format!(
            "DELETE FROM {} WHERE church_id = ? AND ministerio = ? AND membro_id = ?",
            papel.tabela()
        ))
        .bind(church_id)
        .bind(ministerio)
        .bind(membro_id);
        self.db.query(stmt).await?;
        Ok(())
    }
}

/// Item de outro culto da mesma data, para marcar quem está ocupado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ocupacao {
    pub membro_id: String,
    pub ministerio: String,
    pub horario_inicio: String,
    pub horario_fim: String,
}

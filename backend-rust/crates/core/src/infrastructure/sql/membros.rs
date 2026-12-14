//! Repositório SQL de membros. Toda query filtra por `church_id`.

use async_trait::async_trait;
use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, DbValue, Row, Stmt};
use crate::domain::membros::{
    Acesso, Alcance, Contribuicao, DadosMembro, Exportacao, Filtro, MembroBasico, MembroCompleto,
    MembroRepository, MembroResumo, Presenca, Situacao, TermoConsentimento, Vinculo, Vinculos,
};
use crate::domain::rbac::{Escopo, Perfil};
use crate::domain::shared::AppError;
use crate::infrastructure::sql::perfil::apagar_familias_vazias;

const BASICO: &str = "id, nome_completo, nome_exibicao, perfil, vinculo, ativo";
const COMPLETO: &str = "id, nome_completo, nome_exibicao, perfil, vinculo, ativo, cpf, telefone, email, data_batismo, \
     consentimento_lgpd_versao, consentimento_lgpd_em, retencao_ate, anonimizado_em, created_at, \
     (SELECT x.data_nascimento FROM membros_extra x WHERE x.membro_id = membros.id AND x.church_id = membros.church_id) AS data_nascimento, \
     (SELECT x.familia_id FROM membros_extra x WHERE x.membro_id = membros.id AND x.church_id = membros.church_id) AS familia_id, \
     (SELECT f.nome FROM membros_extra x JOIN familias f ON f.id = x.familia_id AND f.church_id = x.church_id \
      WHERE x.membro_id = membros.id AND x.church_id = membros.church_id) AS familia";
const FAMILIA: &str = "(SELECT f.nome FROM membros_extra x JOIN familias f ON f.id = x.familia_id AND f.church_id = x.church_id \
     WHERE x.membro_id = membros.id AND x.church_id = membros.church_id) AS familia";

/// Impede que a escrita deixe a igreja sem Admin ativo.
pub(crate) const NAO_E_ULTIMO_ADMIN: &str = "(perfil <> 'Admin' OR EXISTS (SELECT 1 FROM membros a \
     WHERE a.church_id = membros.church_id AND a.perfil = 'Admin' AND a.ativo = 1 AND a.id <> membros.id \
     AND NOT EXISTS (SELECT 1 FROM membros_extra b WHERE b.membro_id = a.id AND b.bloqueado_em IS NOT NULL)))";

/// Filtro do alcance. O próprio registro é sempre visível (design D2).
fn filtro_alcance(alcance: Alcance, sql: &mut String, args: &mut Vec<DbValue>) {
    sql.push_str("church_id = ?");
    args.push(alcance.church_id.into());
    let subconsulta = match alcance.escopo {
        Escopo::Global => return,
        Escopo::SuaTurma => Some(
            "SELECT em.membro_id FROM ebd_matriculas em JOIN ebd_classes c \
             ON c.id = em.classe_id AND c.church_id = em.church_id \
             WHERE c.church_id = ? AND c.professor_id = ?",
        ),
        Escopo::SuaCelula => Some(
            "SELECT cm.membro_id FROM celula_membros cm JOIN celulas c \
             ON c.id = cm.celula_id AND c.church_id = cm.church_id \
             WHERE c.church_id = ? AND c.lider_id = ?",
        ),
        Escopo::SuaEquipe => Some(
            "SELECT mm.membro_id FROM ministerio_membros mm JOIN ministerio_lideres ml \
             ON ml.church_id = mm.church_id AND ml.ministerio = mm.ministerio \
             WHERE ml.church_id = ? AND ml.membro_id = ?",
        ),
        Escopo::Proprio | Escopo::SeuMinisterio | Escopo::Negado => None,
    };
    args.push(alcance.user_id.into());
    match subconsulta {
        None => sql.push_str(" AND id = ?"),
        Some(subconsulta) => {
            sql.push_str(&format!(" AND (id = ? OR id IN ({subconsulta}))"));
            args.push(alcance.church_id.into());
            args.push(alcance.user_id.into());
        }
    }
}

fn filtro_lista(alcance: Alcance, filtro: &Filtro) -> (String, Vec<DbValue>) {
    let mut sql = String::new();
    let mut args = Vec::new();
    filtro_alcance(alcance, &mut sql, &mut args);
    if let Some(busca) = &filtro.busca {
        let literal = busca
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let padrao = format!("%{literal}%");
        let mut colunas = vec!["nome_completo", "nome_exibicao"];
        if filtro.buscar_email {
            colunas.push("email");
        }
        let termos: Vec<String> = colunas
            .iter()
            .map(|c| format!("{c} LIKE ? ESCAPE '\\'"))
            .collect();
        sql.push_str(&format!(" AND ({})", termos.join(" OR ")));
        args.extend(colunas.iter().map(|_| DbValue::from(padrao.as_str())));
    }
    if let Some(ativo) = filtro.ativo {
        sql.push_str(" AND ativo = ?");
        args.push(ativo.into());
    }
    if let Some(vinculo) = filtro.vinculo {
        sql.push_str(" AND vinculo = ?");
        args.push(vinculo.as_str().into());
    }
    (sql, args)
}

fn basico(row: &Row) -> Result<MembroBasico, DbError> {
    Ok(MembroBasico {
        id: row.text("id")?,
        nome_completo: row.text("nome_completo")?,
        nome_exibicao: row.text("nome_exibicao")?,
        perfil: row.text("perfil")?,
        vinculo: row.text("vinculo")?,
        ativo: row.int("ativo")? == 1,
    })
}

fn completo(row: &Row) -> Result<MembroCompleto, DbError> {
    Ok(MembroCompleto {
        basico: basico(row)?,
        cpf: row.opt_text("cpf")?,
        telefone: row.opt_text("telefone")?,
        email: row.opt_text("email")?,
        data_batismo: row.opt_text("data_batismo")?,
        consentimento_lgpd_versao: row.text("consentimento_lgpd_versao")?,
        consentimento_lgpd_em: row.text("consentimento_lgpd_em")?,
        retencao_ate: row.opt_text("retencao_ate")?,
        anonimizado_em: row.opt_text("anonimizado_em")?,
        created_at: row.text("created_at")?,
        data_nascimento: row.opt_text("data_nascimento")?,
        familia_id: row.opt_text("familia_id")?,
        familia: row.opt_text("familia")?,
    })
}

fn nomes(rows: &[Row]) -> Result<Vec<String>, DbError> {
    rows.iter().map(|r| r.text("nome")).collect()
}

fn selecionar_completo(church_id: Uuid, id: Uuid) -> Stmt {
    Stmt::new(format!(
        "SELECT {COMPLETO} FROM membros WHERE id = ? AND church_id = ?"
    ))
    .bind(id)
    .bind(church_id)
}

/// Turmas, células, ministérios e familiares atuais, nesta ordem.
fn selecionar_vinculos(church_id: Uuid, id: Uuid) -> [Stmt; 4] {
    let familiares = Stmt::new(
        "SELECT m.nome_completo AS nome FROM membros_extra eu \
         JOIN membros_extra x ON x.church_id = eu.church_id AND x.familia_id = eu.familia_id AND x.membro_id <> eu.membro_id \
         JOIN membros m ON m.id = x.membro_id AND m.church_id = x.church_id \
         WHERE eu.church_id = ? AND eu.membro_id = ? ORDER BY m.nome_completo COLLATE NOCASE, m.id",
    )
    .bind(church_id)
    .bind(id);
    let [turmas, celulas, ministerios] = [
        "SELECT c.nome AS nome FROM ebd_matriculas m JOIN ebd_classes c \
         ON c.id = m.classe_id AND c.church_id = m.church_id \
         WHERE m.church_id = ? AND m.membro_id = ? ORDER BY c.nome",
        "SELECT c.nome AS nome FROM celula_membros m JOIN celulas c \
         ON c.id = m.celula_id AND c.church_id = m.church_id \
         WHERE m.church_id = ? AND m.membro_id = ? ORDER BY c.nome",
        "SELECT ministerio AS nome FROM ministerio_membros WHERE church_id = ? AND membro_id = ? \
         ORDER BY ministerio",
    ]
    .map(|sql| Stmt::new(sql).bind(church_id).bind(id));
    [turmas, celulas, ministerios, familiares]
}

/// `INSERT` ou atualização da data de nascimento. `condicao` decide se algo é gravado.
fn gravar_nascimento(church_id: Uuid, id: Uuid, data: Option<String>, condicao: &str) -> Stmt {
    Stmt::new(format!(
        "INSERT INTO membros_extra (membro_id, church_id, data_nascimento) SELECT ?, ?, ? WHERE {condicao} \
         ON CONFLICT(membro_id) DO UPDATE SET data_nascimento = excluded.data_nascimento"
    ))
    .bind(id)
    .bind(church_id)
    .bind(data)
}

/// `INSERT ... SELECT`: sem membro, nenhuma linha de auditoria.
fn auditar(acesso: &Acesso, campos: &str, condicao: &str) -> Stmt {
    Stmt::new(format!(
        "INSERT INTO auditoria_acesso_dados \
         (id, church_id, actor_user_id, target_membro_id, campos_acessados, trace_id, created_at) \
         SELECT ?, church_id, ?, id, {campos}, ?, ? FROM membros WHERE id = ? AND church_id = ?{condicao}"
    ))
    .bind(acesso.id)
    .bind(acesso.ator)
    .bind(acesso.trace_id.as_str())
    .bind(acesso.em.as_str())
    .bind(acesso.alvo)
    .bind(acesso.church_id)
}

/// Sobrescreve os dados pessoais dos membros que casam com `condicao` e remove
/// sessões, convites e vínculos atuais (PRD F2, design D14).
fn anonimizacao(church_id: Uuid, agora: &str, condicao: &str, args: Vec<DbValue>) -> Vec<Stmt> {
    let mut atualizar = Stmt::new(format!(
        "UPDATE membros SET nome_completo = 'Membro Anonimizado', nome_exibicao = 'Anonimizado', \
         cpf = NULL, telefone = NULL, email = NULL, auth0_sub = NULL, data_batismo = NULL, ativo = 0, \
         anonimizado_em = ?, updated_at = ? \
         WHERE church_id = ? AND anonimizado_em IS NULL AND {condicao}"
    ))
    .bind(agora)
    .bind(agora)
    .bind(church_id);
    atualizar.args.extend(args);

    let limpezas = [
        ("sessoes", "user_id"),
        ("convites_acesso", "membro_id"),
        ("celula_membros", "membro_id"),
        ("ministerio_lideres", "membro_id"),
        ("ministerio_membros", "membro_id"),
        ("ebd_matriculas", "membro_id"),
        ("membros_extra", "membro_id"),
        ("inscricoes", "membro_id"),
    ]
    .map(|(tabela, coluna)| {
        Stmt::new(format!(
            "DELETE FROM {tabela} WHERE church_id = ? AND {coluna} IN \
             (SELECT id FROM membros WHERE church_id = ? AND anonimizado_em IS NOT NULL)"
        ))
        .bind(church_id)
        .bind(church_id)
    });
    std::iter::once(atualizar)
        .chain(limpezas)
        .chain([apagar_familias_vazias(church_id)])
        .collect()
}

fn cpf_duplicado(err: DbError) -> AppError {
    match err {
        DbError::Unique(_) => AppError::conflito("ERR_CPF_DUPLICADO"),
        outro => outro.into(),
    }
}

pub struct SqlMembroRepository<'a> {
    pub db: &'a dyn DbPort,
}

#[async_trait(?Send)]
impl MembroRepository for SqlMembroRepository<'_> {
    async fn pesquisar(
        &self,
        alcance: Alcance,
        filtro: &Filtro,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<MembroResumo>, i64), AppError> {
        let (onde, args) = filtro_lista(alcance, filtro);
        let total = Stmt {
            sql: format!("SELECT COUNT(*) AS total FROM membros WHERE {onde}"),
            args: args.clone(),
        };
        let pagina = Stmt {
            sql: format!(
                "SELECT {BASICO}, email, cpf, {FAMILIA} FROM membros WHERE {onde} \
                 ORDER BY nome_completo COLLATE NOCASE, id LIMIT ? OFFSET ?"
            ),
            args,
        }
        .bind(limite)
        .bind(offset);
        let results = self.db.batch(vec![total, pagina]).await?;
        let total = match results.first().and_then(|r| r.rows.first()) {
            Some(row) => row.int("total")?,
            None => 0,
        };
        let mut itens = Vec::new();
        for row in results.get(1).map_or(&[][..], |r| &r.rows) {
            itens.push(MembroResumo {
                basico: basico(row)?,
                email: row.opt_text("email")?,
                cpf: row.opt_text("cpf")?,
                familia: row.opt_text("familia")?,
            });
        }
        Ok((itens, total))
    }

    async fn basico(&self, alcance: Alcance, id: Uuid) -> Result<Option<MembroBasico>, AppError> {
        let mut onde = String::new();
        let mut args = Vec::new();
        filtro_alcance(alcance, &mut onde, &mut args);
        let stmt = Stmt {
            sql: format!("SELECT {BASICO} FROM membros WHERE {onde} AND id = ?"),
            args,
        }
        .bind(id);
        let result = self.db.query(stmt).await?;
        Ok(result.rows.first().map(basico).transpose()?)
    }

    async fn ficha_auditada(
        &self,
        acesso: &Acesso,
    ) -> Result<Option<(MembroCompleto, Vinculos)>, AppError> {
        let campos = "CASE WHEN cpf IS NULL THEN 'telefone' WHEN telefone IS NULL THEN 'cpf' \
                      ELSE 'cpf,telefone' END";
        let mut stmts = vec![
            selecionar_completo(acesso.church_id, acesso.alvo),
            auditar(
                acesso,
                campos,
                " AND (cpf IS NOT NULL OR telefone IS NOT NULL)",
            ),
        ];
        stmts.extend(selecionar_vinculos(acesso.church_id, acesso.alvo));
        let results = self.db.transaction(stmts).await?;
        let linhas = |i: usize| results.get(i).map_or(&[][..], |r| &r.rows);
        let Some(row) = linhas(0).first() else {
            return Ok(None);
        };
        let vinculos = Vinculos {
            turmas: nomes(linhas(2))?,
            celulas: nomes(linhas(3))?,
            ministerios: nomes(linhas(4))?,
            familiares: nomes(linhas(5))?,
        };
        Ok(Some((completo(row)?, vinculos)))
    }

    async fn exportar_auditado(&self, acesso: &Acesso) -> Result<Option<Exportacao>, AppError> {
        let presencas = Stmt::new(
            "SELECT c.data_aula, k.nome AS classe, p.presente FROM ebd_presencas p \
             JOIN ebd_chamadas c ON c.id = p.chamada_id \
             JOIN ebd_classes k ON k.id = c.classe_id AND k.church_id = c.church_id \
             WHERE c.church_id = ? AND p.membro_id = ? ORDER BY c.data_aula DESC",
        )
        .bind(acesso.church_id)
        .bind(acesso.alvo);
        let contribuicoes = Stmt::new(
            "SELECT l.created_at, l.competencia, f.nome AS fundo, l.categoria, l.tipo, l.valor_centavos, \
             EXISTS (SELECT 1 FROM lancamentos_financeiros e WHERE e.church_id = l.church_id \
               AND e.lancamento_estornado_id = l.id) AS estornado \
             FROM lancamentos_financeiros l JOIN fundos f ON f.id = l.fundo_id AND f.church_id = l.church_id \
             WHERE l.church_id = ? AND l.membro_id = ? ORDER BY l.created_at DESC",
        )
        .bind(acesso.church_id)
        .bind(acesso.alvo);
        let mut stmts = vec![
            selecionar_completo(acesso.church_id, acesso.alvo),
            auditar(acesso, "'exportacao_lgpd'", ""),
            presencas,
            contribuicoes,
        ];
        stmts.extend(selecionar_vinculos(acesso.church_id, acesso.alvo));
        let results = self.db.transaction(stmts).await?;
        let linhas = |i: usize| results.get(i).map_or(&[][..], |r| &r.rows);
        let Some(row) = linhas(0).first() else {
            return Ok(None);
        };
        let presencas = linhas(2)
            .iter()
            .map(|r| {
                Ok(Presenca {
                    data_aula: r.text("data_aula")?,
                    classe: r.text("classe")?,
                    presente: r.int("presente")? == 1,
                })
            })
            .collect::<Result<_, DbError>>()?;
        let contribuicoes = linhas(3)
            .iter()
            .map(|r| {
                Ok(Contribuicao {
                    data: r.text("created_at")?,
                    competencia: r.text("competencia")?,
                    fundo: r.text("fundo")?,
                    categoria: r.text("categoria")?,
                    tipo: r.text("tipo")?,
                    valor_centavos: r.int("valor_centavos")?,
                    estornado: r.int("estornado")? == 1,
                })
            })
            .collect::<Result<_, DbError>>()?;
        Ok(Some(Exportacao {
            gerado_em: acesso.em.clone(),
            cadastro: completo(row)?,
            vinculos: Vinculos {
                turmas: nomes(linhas(4))?,
                celulas: nomes(linhas(5))?,
                ministerios: nomes(linhas(6))?,
                familiares: nomes(linhas(7))?,
            },
            presencas,
            contribuicoes,
        }))
    }

    async fn situacao(&self, church_id: Uuid, id: Uuid) -> Result<Option<Situacao>, AppError> {
        let stmt = Stmt::new(
            "SELECT perfil, vinculo, ativo, anonimizado_em FROM membros WHERE id = ? AND church_id = ?",
        )
        .bind(id)
        .bind(church_id);
        let result = self.db.query(stmt).await?;
        let Some(row) = result.rows.first() else {
            return Ok(None);
        };
        Ok(Some(Situacao {
            perfil: Perfil::parse(&row.text("perfil")?).ok_or_else(AppError::interno)?,
            vinculo: Vinculo::parse(&row.text("vinculo")?).ok_or_else(AppError::interno)?,
            ativo: row.int("ativo")? == 1,
            anonimizado: row.opt_text("anonimizado_em")?.is_some(),
        }))
    }

    async fn criar(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosMembro,
        termo: &TermoConsentimento,
    ) -> Result<(), AppError> {
        let stmt = Stmt::new(
            "INSERT INTO membros (id, church_id, nome_completo, nome_exibicao, cpf, telefone, email, \
             data_batismo, perfil, vinculo, consentimento_lgpd_versao, consentimento_lgpd_em, \
             created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(church_id)
        .bind(dados.nome_completo.as_str())
        .bind(dados.nome_exibicao.as_str())
        .bind(dados.cpf.clone())
        .bind(dados.telefone.clone())
        .bind(dados.email.clone())
        .bind(dados.data_batismo.clone())
        .bind(dados.perfil.as_str())
        .bind(dados.vinculo.as_str())
        .bind(termo.versao.as_str())
        .bind(termo.em.as_str())
        .bind(termo.em.as_str())
        .bind(termo.em.as_str());
        let mut stmts = vec![stmt];
        if dados.data_nascimento.is_some() {
            stmts.push(gravar_nascimento(
                church_id,
                id,
                dados.data_nascimento.clone(),
                "true",
            ));
        }
        self.db.transaction(stmts).await.map_err(cpf_duplicado)?;
        Ok(())
    }

    async fn atualizar(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosMembro,
        agora: &str,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(format!(
            "UPDATE membros SET nome_completo = ?, nome_exibicao = ?, cpf = ?, telefone = ?, email = ?, \
             data_batismo = ?, perfil = ?, vinculo = ?, updated_at = ? \
             WHERE id = ? AND church_id = ? AND anonimizado_em IS NULL \
             AND (? = 'Admin' OR {NAO_E_ULTIMO_ADMIN})"
        ))
        .bind(dados.nome_completo.as_str())
        .bind(dados.nome_exibicao.as_str())
        .bind(dados.cpf.clone())
        .bind(dados.telefone.clone())
        .bind(dados.email.clone())
        .bind(dados.data_batismo.clone())
        .bind(dados.perfil.as_str())
        .bind(dados.vinculo.as_str())
        .bind(agora)
        .bind(id)
        .bind(church_id)
        .bind(dados.perfil.as_str());
        // `changes() = 1`: só grava se o `UPDATE` anterior alterou o membro.
        let nascimento = gravar_nascimento(
            church_id,
            id,
            dados.data_nascimento.clone(),
            "changes() = 1",
        );
        let results = self
            .db
            .transaction(vec![stmt, nascimento])
            .await
            .map_err(cpf_duplicado)?;
        Ok(results.first().is_some_and(|r| r.rows_affected == 1))
    }

    async fn inativar(
        &self,
        church_id: Uuid,
        id: Uuid,
        retencao_ate: &str,
        agora: &str,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(format!(
            "UPDATE membros SET ativo = 0, retencao_ate = ?, updated_at = ? \
             WHERE id = ? AND church_id = ? AND ativo = 1 AND {NAO_E_ULTIMO_ADMIN}"
        ))
        .bind(retencao_ate)
        .bind(agora)
        .bind(id)
        .bind(church_id);
        Ok(self.db.query(stmt).await?.rows_affected == 1)
    }

    async fn reativar(&self, church_id: Uuid, id: Uuid, agora: &str) -> Result<(), AppError> {
        let stmt = Stmt::new(
            "UPDATE membros SET ativo = 1, retencao_ate = NULL, updated_at = ? \
             WHERE id = ? AND church_id = ? AND anonimizado_em IS NULL",
        )
        .bind(agora)
        .bind(id)
        .bind(church_id);
        self.db.query(stmt).await?;
        Ok(())
    }

    async fn anonimizar(&self, church_id: Uuid, id: Uuid, agora: &str) -> Result<bool, AppError> {
        let condicao = format!("id = ? AND {NAO_E_ULTIMO_ADMIN}");
        let stmts = anonimizacao(church_id, agora, &condicao, vec![id.into()]);
        let results = self.db.transaction(stmts).await?;
        Ok(results.first().is_some_and(|r| r.rows_affected == 1))
    }

    async fn anonimizar_vencidos(&self, church_id: Uuid, agora: &str) -> Result<u64, AppError> {
        let condicao = "ativo = 0 AND retencao_ate IS NOT NULL AND retencao_ate < ?";
        let stmts = anonimizacao(church_id, agora, condicao, vec![agora.into()]);
        let results = self.db.transaction(stmts).await?;
        Ok(results.first().map_or(0, |r| r.rows_affected))
    }
}

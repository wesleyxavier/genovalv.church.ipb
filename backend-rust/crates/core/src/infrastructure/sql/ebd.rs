//! Repositório SQL da EBD. Toda query filtra por `church_id`.

use async_trait::async_trait;
use uuid::Uuid;

use crate::application::ports::{DbError, DbPort, QueryResult, Row, Stmt};
use crate::domain::ebd::{
    Aluno, Campo, Chamada, Classe, ClasseDetalhe, DadosChamada, DadosClasse, EbdRepository,
    Gravacao, Marcado, Periodo, PresencaGravada, ResumoChamada, Turmas,
};
use crate::domain::shared::AppError;

const CLASSES: &str = "SELECT c.id, c.nome, c.faixa_etaria, c.professor_id, p.nome_exibicao AS professor_nome, \
     c.ativa, (SELECT COUNT(*) FROM ebd_matriculas m JOIN membros a ON a.id = m.membro_id \
       AND a.church_id = m.church_id WHERE m.church_id = c.church_id AND m.classe_id = c.id \
       AND a.ativo = 1) AS total_alunos \
     FROM ebd_classes c JOIN membros p ON p.id = c.professor_id AND p.church_id = c.church_id \
     WHERE c.church_id = ? AND (? IS NULL OR c.professor_id = ?)";

const ALUNOS: &str = "SELECT m.classe_id, a.id AS membro_id, a.nome_completo AS nome FROM ebd_matriculas m \
     JOIN ebd_classes c ON c.id = m.classe_id AND c.church_id = m.church_id \
     JOIN membros a ON a.id = m.membro_id AND a.church_id = m.church_id \
     WHERE c.church_id = ? AND (? IS NULL OR c.professor_id = ?) AND a.ativo = 1";

/// Membro ativo da igreja, com dois parâmetros: `id` e `church_id`.
const MEMBRO_ATIVO: &str =
    "EXISTS (SELECT 1 FROM membros WHERE id = ? AND church_id = ? AND ativo = 1)";

fn turmas_stmt(sql: String, turmas: Turmas) -> Stmt {
    let professor = turmas.professor.map(|p| p.to_string());
    Stmt::new(sql)
        .bind(turmas.church_id)
        .bind(professor.clone())
        .bind(professor)
}

fn classe(row: &Row) -> Result<Classe, DbError> {
    Ok(Classe {
        id: row.text("id")?,
        nome: row.text("nome")?,
        faixa_etaria: row.opt_text("faixa_etaria")?,
        professor_id: row.text("professor_id")?,
        professor_nome: row.text("professor_nome")?,
        ativa: row.int("ativa")? == 1,
        total_alunos: row.int("total_alunos")?,
    })
}

fn aluno(row: &Row) -> Result<(String, Aluno), DbError> {
    Ok((
        row.text("classe_id")?,
        Aluno {
            membro_id: row.text("membro_id")?,
            nome: row.text("nome")?,
        },
    ))
}

fn linhas(results: &[QueryResult], i: usize) -> &[Row] {
    results.get(i).map_or(&[][..], |r| &r.rows)
}

/// Três consultas que juntas descrevem as chamadas do período: cabeçalhos, instantes
/// por campo e presenças.
fn consultas_de_chamadas(turmas: Turmas, periodo: Periodo<'_>) -> [Stmt; 3] {
    let filtro = match periodo {
        Periodo::Data(..) => "h.classe_id = ? AND h.data_aula = ?",
        Periodo::Desde(_) => "h.data_aula >= ?",
    };
    let onde = format!(
        "FROM ebd_chamadas h JOIN ebd_classes c ON c.id = h.classe_id AND c.church_id = h.church_id \
         WHERE c.church_id = ? AND (? IS NULL OR c.professor_id = ?) AND {filtro}"
    );
    let cabecalhos = format!(
        "SELECT h.id, h.classe_id, h.data_aula, h.visitantes_qtd, h.biblias_qtd, h.revistas_qtd, \
         h.oferta_centavos, (SELECT o.status FROM ofertas_ebd_pendentes o \
         WHERE o.church_id = h.church_id AND o.chamada_id = h.id) AS oferta_status {onde} \
         ORDER BY h.data_aula DESC"
    );
    let campos = format!(
        "SELECT chamada_id, campo, updated_at FROM ebd_chamada_campos \
         WHERE chamada_id IN (SELECT h.id {onde})"
    );
    let presencas = format!(
        "SELECT chamada_id, membro_id, presente, updated_at FROM ebd_presencas \
         WHERE chamada_id IN (SELECT h.id {onde}) ORDER BY membro_id"
    );
    [cabecalhos, campos, presencas].map(|sql| {
        let stmt = turmas_stmt(sql, turmas);
        match periodo {
            Periodo::Data(classe_id, data) => stmt.bind(classe_id).bind(data),
            Periodo::Desde(data) => stmt.bind(data),
        }
    })
}

fn montar_chamadas(results: &[QueryResult], inicio: usize) -> Result<Vec<Chamada>, AppError> {
    let mut ids = Vec::new();
    let mut chamadas = Vec::new();
    for row in linhas(results, inicio) {
        ids.push(row.text("id")?);
        let mut chamada = Chamada {
            classe_id: row.text("classe_id")?,
            data_aula: row.text("data_aula")?,
            registrada: true,
            oferta_status: row.opt_text("oferta_status")?,
            ..Chamada::default()
        };
        for campo in Campo::ALL {
            *chamada.marcado(campo) = Marcado {
                valor: row.int(campo.coluna())?,
                updated_at: None,
            };
        }
        chamadas.push(chamada);
    }
    let posicao = |id: &str| ids.iter().position(|i| i == id);
    for row in linhas(results, inicio + 1) {
        let nome = row.text("campo")?;
        let campo = Campo::ALL.into_iter().find(|c| c.coluna() == nome);
        if let (Some(i), Some(campo)) = (posicao(&row.text("chamada_id")?), campo) {
            chamadas[i].marcado(campo).updated_at = Some(row.text("updated_at")?);
        }
    }
    for row in linhas(results, inicio + 2) {
        if let Some(i) = posicao(&row.text("chamada_id")?) {
            chamadas[i].presencas.push(PresencaGravada {
                membro_id: row.text("membro_id")?,
                presente: row.int("presente")? == 1,
                updated_at: row.text("updated_at")?,
            });
        }
    }
    Ok(chamadas)
}

/// Condição e argumentos que localizam a chamada gravada.
const DA_CHAMADA: &str = "church_id = ? AND classe_id = ? AND data_aula = ?";

fn localizar(stmt: Stmt, g: &Gravacao<'_>) -> Stmt {
    stmt.bind(g.church_id).bind(g.classe_id).bind(g.data_aula)
}

/// Escritas da chamada: cria o cabeçalho, aplica cada presença e campo somente quando o
/// instante recebido é mais novo (empate mantém o gravado) e sincroniza a oferta pendente.
fn escritas(g: &Gravacao<'_>, dados: &DadosChamada) -> Vec<Stmt> {
    let mut stmts = vec![
        Stmt::new(
            "INSERT INTO ebd_chamadas (id, church_id, classe_id, data_aula, registrado_por, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT (classe_id, data_aula) DO NOTHING",
        )
        .bind(g.chamada_id)
        .bind(g.church_id)
        .bind(g.classe_id)
        .bind(g.data_aula)
        .bind(g.autor)
        .bind(g.agora)
        .bind(g.agora),
    ];

    for presenca in &dados.presencas {
        let stmt = Stmt::new(format!(
            "INSERT INTO ebd_presencas (chamada_id, membro_id, presente, updated_at) \
             SELECT id, ?, ?, ? FROM ebd_chamadas WHERE {DA_CHAMADA} \
             ON CONFLICT (chamada_id, membro_id) DO UPDATE SET presente = excluded.presente, \
             updated_at = excluded.updated_at WHERE excluded.updated_at > ebd_presencas.updated_at"
        ))
        .bind(presenca.membro_id)
        .bind(presenca.presente)
        .bind(presenca.updated_at.as_str());
        stmts.push(localizar(stmt, g));
    }

    for lancado in &dados.campos {
        let coluna = lancado.campo.coluna();
        // A oferta confirmada pela Tesouraria não muda mais (design D17).
        let confirmada = if lancado.campo == Campo::Oferta {
            " AND NOT EXISTS (SELECT 1 FROM ofertas_ebd_pendentes o WHERE o.chamada_id = ebd_chamadas.id \
             AND o.status = 'CONFIRMADA')"
        } else {
            ""
        };
        let valor = Stmt::new(format!(
            "UPDATE ebd_chamadas SET {coluna} = ? WHERE {DA_CHAMADA}{confirmada} AND NOT EXISTS \
             (SELECT 1 FROM ebd_chamada_campos f WHERE f.chamada_id = ebd_chamadas.id AND f.campo = ? \
             AND f.updated_at >= ?)"
        ))
        .bind(lancado.valor);
        stmts.push(
            localizar(valor, g)
                .bind(coluna)
                .bind(lancado.updated_at.as_str()),
        );
        let instante = Stmt::new(format!(
            "INSERT INTO ebd_chamada_campos (chamada_id, campo, updated_at) \
             SELECT id, ?, ? FROM ebd_chamadas WHERE {DA_CHAMADA}{confirmada} \
             ON CONFLICT (chamada_id, campo) DO UPDATE SET updated_at = excluded.updated_at \
             WHERE excluded.updated_at > ebd_chamada_campos.updated_at"
        ))
        .bind(coluna)
        .bind(lancado.updated_at.as_str());
        stmts.push(localizar(instante, g));
    }

    let cabecalho = Stmt::new(format!(
        "UPDATE ebd_chamadas SET updated_at = ? WHERE {DA_CHAMADA}"
    ))
    .bind(g.agora);
    let pendencia = Stmt::new(format!(
        "INSERT INTO ofertas_ebd_pendentes (id, church_id, chamada_id, valor_centavos, status, created_at) \
         SELECT ?, church_id, id, oferta_centavos, 'PENDENTE', ? FROM ebd_chamadas \
         WHERE {DA_CHAMADA} AND oferta_centavos > 0 \
         ON CONFLICT (chamada_id) DO UPDATE SET valor_centavos = excluded.valor_centavos \
         WHERE ofertas_ebd_pendentes.status = 'PENDENTE'"
    ))
    .bind(g.oferta_id)
    .bind(g.agora);
    let zerada = Stmt::new(format!(
        "DELETE FROM ofertas_ebd_pendentes WHERE church_id = ? AND status = 'PENDENTE' AND chamada_id IN \
         (SELECT id FROM ebd_chamadas WHERE {DA_CHAMADA} AND oferta_centavos = 0)"
    ))
    .bind(g.church_id);
    stmts.extend([cabecalho, pendencia, zerada].map(|s| localizar(s, g)));
    stmts
}

pub struct SqlEbdRepository<'a> {
    pub db: &'a dyn DbPort,
}

impl SqlEbdRepository<'_> {
    async fn salvar_classe(&self, stmt: Stmt) -> Result<bool, AppError> {
        Ok(self.db.query(stmt).await?.rows_affected == 1)
    }
}

#[async_trait(?Send)]
impl EbdRepository for SqlEbdRepository<'_> {
    async fn classes(&self, turmas: Turmas, inativas: bool) -> Result<Vec<Classe>, AppError> {
        let ativas = if inativas { "" } else { " AND c.ativa = 1" };
        let sql = format!("{CLASSES}{ativas} ORDER BY c.ativa DESC, c.nome COLLATE NOCASE, c.id");
        let result = self.db.query(turmas_stmt(sql, turmas)).await?;
        Ok(result.rows.iter().map(classe).collect::<Result<_, _>>()?)
    }

    async fn classe(&self, turmas: Turmas, id: Uuid) -> Result<Option<ClasseDetalhe>, AppError> {
        let cabecalho = turmas_stmt(format!("{CLASSES} AND c.id = ?"), turmas).bind(id);
        let alunos = turmas_stmt(
            format!("{ALUNOS} AND c.id = ? ORDER BY a.nome_completo COLLATE NOCASE, a.id"),
            turmas,
        )
        .bind(id);
        let results = self.db.batch(vec![cabecalho, alunos]).await?;
        let Some(row) = linhas(&results, 0).first() else {
            return Ok(None);
        };
        let alunos = linhas(&results, 1)
            .iter()
            .map(|r| aluno(r).map(|(_, a)| a))
            .collect::<Result<_, _>>()?;
        Ok(Some(ClasseDetalhe {
            classe: classe(row)?,
            alunos,
        }))
    }

    async fn criar_classe(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosClasse,
        agora: &str,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(format!(
            "INSERT INTO ebd_classes (id, church_id, nome, faixa_etaria, professor_id, ativa, created_at, updated_at) \
             SELECT ?, ?, ?, ?, ?, ?, ?, ? WHERE {MEMBRO_ATIVO}"
        ))
        .bind(id)
        .bind(church_id)
        .bind(dados.nome.as_str())
        .bind(dados.faixa_etaria.clone())
        .bind(dados.professor_id)
        .bind(dados.ativa)
        .bind(agora)
        .bind(agora)
        .bind(dados.professor_id)
        .bind(church_id);
        self.salvar_classe(stmt).await
    }

    async fn atualizar_classe(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosClasse,
        agora: &str,
    ) -> Result<bool, AppError> {
        let stmt = Stmt::new(format!(
            "UPDATE ebd_classes SET nome = ?, faixa_etaria = ?, professor_id = ?, ativa = ?, updated_at = ? \
             WHERE id = ? AND church_id = ? AND {MEMBRO_ATIVO}"
        ))
        .bind(dados.nome.as_str())
        .bind(dados.faixa_etaria.clone())
        .bind(dados.professor_id)
        .bind(dados.ativa)
        .bind(agora)
        .bind(id)
        .bind(church_id)
        .bind(dados.professor_id)
        .bind(church_id);
        self.salvar_classe(stmt).await
    }

    async fn existe_classe(&self, church_id: Uuid, id: Uuid) -> Result<bool, AppError> {
        let stmt = Stmt::new("SELECT id FROM ebd_classes WHERE id = ? AND church_id = ?")
            .bind(id)
            .bind(church_id);
        Ok(!self.db.query(stmt).await?.rows.is_empty())
    }

    async fn matricular(
        &self,
        church_id: Uuid,
        classe_id: Uuid,
        membro_id: Uuid,
        agora: &str,
    ) -> Result<bool, AppError> {
        let inserir = Stmt::new(format!(
            "INSERT INTO ebd_matriculas (classe_id, membro_id, church_id, created_at) \
             SELECT id, ?, church_id, ? FROM ebd_classes WHERE id = ? AND church_id = ? AND {MEMBRO_ATIVO} \
             ON CONFLICT (classe_id, membro_id) DO NOTHING"
        ))
        .bind(membro_id)
        .bind(agora)
        .bind(classe_id)
        .bind(church_id)
        .bind(membro_id)
        .bind(church_id);
        let matriculado = Stmt::new(
            "SELECT membro_id FROM ebd_matriculas WHERE church_id = ? AND classe_id = ? AND membro_id = ?",
        )
        .bind(church_id)
        .bind(classe_id)
        .bind(membro_id);
        let results = self.db.transaction(vec![inserir, matriculado]).await?;
        Ok(!linhas(&results, 1).is_empty())
    }

    async fn desmatricular(
        &self,
        church_id: Uuid,
        classe_id: Uuid,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        let stmt = Stmt::new(
            "DELETE FROM ebd_matriculas WHERE church_id = ? AND classe_id = ? AND membro_id = ?",
        )
        .bind(church_id)
        .bind(classe_id)
        .bind(membro_id);
        self.db.query(stmt).await?;
        Ok(())
    }

    async fn alunos(&self, turmas: Turmas) -> Result<Vec<(String, Aluno)>, AppError> {
        let sql = format!("{ALUNOS} AND c.ativa = 1 ORDER BY a.nome_completo COLLATE NOCASE, a.id");
        let result = self.db.query(turmas_stmt(sql, turmas)).await?;
        Ok(result.rows.iter().map(aluno).collect::<Result<_, _>>()?)
    }

    async fn chamadas(
        &self,
        turmas: Turmas,
        periodo: Periodo<'_>,
    ) -> Result<Vec<Chamada>, AppError> {
        let stmts = consultas_de_chamadas(turmas, periodo).to_vec();
        let results = self.db.batch(stmts).await?;
        montar_chamadas(&results, 0)
    }

    async fn historico(
        &self,
        church_id: Uuid,
        classe_id: Uuid,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<ResumoChamada>, i64), AppError> {
        let total = Stmt::new(
            "SELECT COUNT(*) AS total FROM ebd_chamadas WHERE church_id = ? AND classe_id = ?",
        )
        .bind(church_id)
        .bind(classe_id);
        let pagina = Stmt::new(
            "SELECT h.data_aula, h.visitantes_qtd, h.biblias_qtd, h.revistas_qtd, h.oferta_centavos, \
             (SELECT COUNT(*) FROM ebd_presencas p WHERE p.chamada_id = h.id AND p.presente = 1) AS presentes, \
             (SELECT COUNT(*) FROM ebd_presencas p WHERE p.chamada_id = h.id) AS total \
             FROM ebd_chamadas h WHERE h.church_id = ? AND h.classe_id = ? \
             ORDER BY h.data_aula DESC LIMIT ? OFFSET ?",
        )
        .bind(church_id)
        .bind(classe_id)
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
                Ok(ResumoChamada {
                    data_aula: r.text("data_aula")?,
                    presentes: r.int("presentes")?,
                    total: r.int("total")?,
                    visitantes_qtd: r.int("visitantes_qtd")?,
                    biblias_qtd: r.int("biblias_qtd")?,
                    revistas_qtd: r.int("revistas_qtd")?,
                    oferta_centavos: r.int("oferta_centavos")?,
                })
            })
            .collect::<Result<_, DbError>>()?;
        Ok((itens, total))
    }

    async fn gravar(
        &self,
        gravacao: Gravacao<'_>,
        dados: &DadosChamada,
    ) -> Result<Chamada, AppError> {
        let mut stmts = escritas(&gravacao, dados);
        let inicio = stmts.len();
        let turmas = Turmas {
            church_id: gravacao.church_id,
            professor: None,
        };
        let periodo = Periodo::Data(gravacao.classe_id, gravacao.data_aula);
        stmts.extend(consultas_de_chamadas(turmas, periodo));
        let results = self.db.transaction(stmts).await?;
        montar_chamadas(&results, inicio)?
            .pop()
            .ok_or_else(AppError::interno)
    }
}

//! Casos de uso da EBD (spec `ebd`). A autorização de rota vem do RBAC; aqui o escopo
//! `SuaTurma` restringe às classes do professor, e o que está fora responde 404.

use chrono::Duration;
use serde::Serialize;
use uuid::Uuid;

use super::AppState;
use crate::domain::ebd::{
    Aluno, Chamada, ChamadaEntrada, Classe, ClasseDetalhe, ClasseEntrada, DadosChamada,
    DadosClasse, EbdRepository, Gravacao, Periodo, ResumoChamada, Turmas, fmt_lww, validar_data,
};
use crate::domain::rbac::Escopo;
use crate::domain::shared::{AppError, FieldError, RequestContext, fmt_utc, hoje_sao_paulo};
use crate::infrastructure::sql::ebd::SqlEbdRepository;

/// Aviso quando a oferta já foi confirmada pela Tesouraria.
pub const WARN_OFERTA_JA_CONFIRMADA: &str = "WARN_OFERTA_JA_CONFIRMADA";
/// Janela de chamadas levada no pacote offline.
const DIAS_NO_PACOTE: i64 = 35;

fn repositorio(state: &AppState) -> SqlEbdRepository<'_> {
    SqlEbdRepository {
        db: state.db.as_ref(),
    }
}

fn turmas(ctx: &RequestContext, escopo: Escopo) -> Turmas {
    Turmas {
        church_id: ctx.church_id,
        professor: (escopo != Escopo::Global).then_some(ctx.user_id),
    }
}

async fn classe_visivel(
    repo: &SqlEbdRepository<'_>,
    turmas: Turmas,
    id: Uuid,
) -> Result<ClasseDetalhe, AppError> {
    repo.classe(turmas, id)
        .await?
        .ok_or_else(AppError::nao_encontrado)
}

fn professor_invalido() -> AppError {
    AppError::validacao(vec![FieldError::new(
        "professor_id",
        "ERR_PROFESSOR_INVALIDO",
    )])
}

pub struct ListarClassesUseCase<'a> {
    pub state: &'a AppState,
}

impl ListarClassesUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
    ) -> Result<Vec<Classe>, AppError> {
        repositorio(self.state)
            .classes(turmas(ctx, escopo), escopo == Escopo::Global)
            .await
    }
}

pub struct DetalharClasseUseCase<'a> {
    pub state: &'a AppState,
}

impl DetalharClasseUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
        id: Uuid,
    ) -> Result<ClasseDetalhe, AppError> {
        classe_visivel(&repositorio(self.state), turmas(ctx, escopo), id).await
    }
}

pub struct SalvarClasseUseCase<'a> {
    pub state: &'a AppState,
}

impl SalvarClasseUseCase<'_> {
    pub async fn criar(
        &self,
        ctx: &RequestContext,
        entrada: &ClasseEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosClasse::validar(entrada)?;
        let id = self.state.ids.uuid_v7();
        let agora = fmt_utc(self.state.clock.now_utc());
        let criada = repositorio(self.state)
            .criar_classe(ctx.church_id, id, &dados, &agora)
            .await?;
        criada.then_some(id).ok_or_else(professor_invalido)
    }

    pub async fn atualizar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &ClasseEntrada,
    ) -> Result<(), AppError> {
        let dados = DadosClasse::validar(entrada)?;
        let repo = repositorio(self.state);
        if !repo.existe_classe(ctx.church_id, id).await? {
            return Err(AppError::nao_encontrado());
        }
        let agora = fmt_utc(self.state.clock.now_utc());
        let salva = repo
            .atualizar_classe(ctx.church_id, id, &dados, &agora)
            .await?;
        salva.then_some(()).ok_or_else(professor_invalido)
    }
}

pub struct MatricularUseCase<'a> {
    pub state: &'a AppState,
}

impl MatricularUseCase<'_> {
    /// Repetir a matrícula é sucesso, sem duplicar.
    pub async fn matricular(
        &self,
        ctx: &RequestContext,
        classe_id: Uuid,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        let repo = repositorio(self.state);
        if !repo.existe_classe(ctx.church_id, classe_id).await? {
            return Err(AppError::nao_encontrado());
        }
        let agora = fmt_utc(self.state.clock.now_utc());
        let matriculado = repo
            .matricular(ctx.church_id, classe_id, membro_id, &agora)
            .await?;
        matriculado
            .then_some(())
            .ok_or_else(|| AppError::regra("ERR_ALUNO_INVALIDO"))
    }

    pub async fn desmatricular(
        &self,
        ctx: &RequestContext,
        classe_id: Uuid,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        let repo = repositorio(self.state);
        if !repo.existe_classe(ctx.church_id, classe_id).await? {
            return Err(AppError::nao_encontrado());
        }
        repo.desmatricular(ctx.church_id, classe_id, membro_id)
            .await
    }
}

/// Chamada de uma data com a lista atual de alunos.
#[derive(Debug, Serialize)]
pub struct FolhaChamada {
    #[serde(flatten)]
    pub chamada: Chamada,
    pub classe: Classe,
    pub alunos: Vec<Aluno>,
}

pub struct ConsultarChamadaUseCase<'a> {
    pub state: &'a AppState,
}

impl ConsultarChamadaUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
        classe_id: Uuid,
        data: &str,
    ) -> Result<FolhaChamada, AppError> {
        validar_data(data, self.state.clock.now_utc())?;
        let repo = repositorio(self.state);
        let turmas = turmas(ctx, escopo);
        let detalhe = classe_visivel(&repo, turmas, classe_id).await?;
        let chamada = repo
            .chamadas(turmas, Periodo::Data(classe_id, data))
            .await?
            .pop()
            .unwrap_or_else(|| Chamada::vazia(classe_id, data));
        Ok(FolhaChamada {
            chamada,
            classe: detalhe.classe,
            alunos: detalhe.alunos,
        })
    }

    pub async fn historico(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
        classe_id: Uuid,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<ResumoChamada>, i64), AppError> {
        let repo = repositorio(self.state);
        classe_visivel(&repo, turmas(ctx, escopo), classe_id).await?;
        repo.historico(ctx.church_id, classe_id, limite, offset)
            .await
    }
}

#[derive(Debug, Serialize)]
pub struct ChamadaRegistrada {
    pub chamada: Chamada,
    pub warnings: Vec<&'static str>,
}

pub struct RegistrarChamadaUseCase<'a> {
    pub state: &'a AppState,
}

impl RegistrarChamadaUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
        classe_id: Uuid,
        data: &str,
        entrada: &ChamadaEntrada,
    ) -> Result<ChamadaRegistrada, AppError> {
        let agora = self.state.clock.now_utc();
        validar_data(data, agora)?;
        let dados = DadosChamada::validar(entrada, agora)?;
        let repo = repositorio(self.state);
        let detalhe = classe_visivel(&repo, turmas(ctx, escopo), classe_id).await?;
        let matriculado = |id: Uuid| {
            let id = id.to_string();
            detalhe.alunos.iter().any(|a| a.membro_id == id)
        };
        if !dados.presencas.iter().all(|p| matriculado(p.membro_id)) {
            return Err(AppError::regra("ERR_ALUNO_NAO_MATRICULADO"));
        }
        let carimbo = fmt_lww(agora);
        let gravacao = Gravacao {
            church_id: ctx.church_id,
            classe_id,
            data_aula: data,
            autor: ctx.user_id,
            agora: &carimbo,
            chamada_id: self.state.ids.uuid_v7(),
            oferta_id: self.state.ids.uuid_v7(),
        };
        let chamada = repo.gravar(gravacao, &dados).await?;
        let recusada = chamada.oferta_status.as_deref() == Some("CONFIRMADA")
            && dados
                .oferta()
                .is_some_and(|v| v != chamada.oferta_centavos.valor);
        let warnings = recusada
            .then_some(WARN_OFERTA_JA_CONFIRMADA)
            .into_iter()
            .collect();
        Ok(ChamadaRegistrada { chamada, warnings })
    }
}

#[derive(Debug, Serialize)]
pub struct ClasseComAlunos {
    #[serde(flatten)]
    pub classe: Classe,
    pub alunos: Vec<Aluno>,
}

/// Tudo que o professor precisa para fazer a chamada sem rede.
#[derive(Debug, Serialize)]
pub struct PacoteOffline {
    pub gerado_em: String,
    pub hoje: String,
    pub classes: Vec<ClasseComAlunos>,
    pub chamadas: Vec<Chamada>,
}

pub struct PacoteOfflineUseCase<'a> {
    pub state: &'a AppState,
}

impl PacoteOfflineUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
    ) -> Result<PacoteOffline, AppError> {
        let agora = self.state.clock.now_utc();
        let desde = hoje_sao_paulo(agora - Duration::days(DIAS_NO_PACOTE));
        let repo = repositorio(self.state);
        let turmas = turmas(ctx, escopo);
        let classes = repo.classes(turmas, false).await?;
        let mut alunos = repo.alunos(turmas).await?;
        let chamadas = repo.chamadas(turmas, Periodo::Desde(&desde)).await?;
        let classes = classes
            .into_iter()
            .map(|classe| ClasseComAlunos {
                alunos: alunos
                    .extract_if(.., |(id, _)| *id == classe.id)
                    .map(|(_, aluno)| aluno)
                    .collect(),
                classe,
            })
            .collect();
        Ok(PacoteOffline {
            gerado_em: fmt_utc(agora),
            hoje: hoje_sao_paulo(agora),
            classes,
            chamadas,
        })
    }
}

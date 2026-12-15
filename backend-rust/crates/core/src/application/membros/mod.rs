//! Casos de uso de membros e LGPD (spec `membros-lgpd`).

use uuid::Uuid;

use super::AppState;
use crate::domain::membros::{
    Acesso, Alcance, DadosMembro, Exportacao, Filtro, MembroBasico, MembroCompleto, MembroEntrada,
    MembroRepository, MembroResumo, Situacao, TermoConsentimento, Vinculo, Vinculos,
};
use crate::domain::rbac::{Escopo, Perfil};
use crate::domain::shared::{AppError, RequestContext, fmt_utc};
use crate::infrastructure::sql::membros::SqlMembroRepository;

fn repositorio(state: &AppState) -> SqlMembroRepository<'_> {
    SqlMembroRepository {
        db: state.db.as_ref(),
    }
}

fn alcance(ctx: &RequestContext, escopo: Escopo) -> Alcance {
    Alcance {
        church_id: ctx.church_id,
        user_id: ctx.user_id,
        escopo,
    }
}

fn acesso(state: &AppState, ctx: &RequestContext, alvo: Uuid) -> Acesso {
    Acesso {
        id: state.ids.uuid_v7(),
        church_id: ctx.church_id,
        ator: ctx.user_id,
        alvo,
        trace_id: ctx.trace_id.clone(),
        em: fmt_utc(state.clock.now_utc()),
    }
}

/// Alvo existente e ainda não anonimizado.
async fn alvo_editavel(
    repo: &SqlMembroRepository<'_>,
    church_id: Uuid,
    id: Uuid,
) -> Result<Situacao, AppError> {
    let situacao = repo
        .situacao(church_id, id)
        .await?
        .ok_or_else(AppError::nao_encontrado)?;
    if situacao.anonimizado {
        return Err(AppError::conflito("ERR_MEMBRO_ANONIMIZADO"));
    }
    Ok(situacao)
}

/// Somente Admin altera um Admin (design D3).
fn proteger_admin(ctx: &RequestContext, alvo: Perfil) -> Result<(), AppError> {
    if alvo == Perfil::Admin && ctx.perfil != Perfil::Admin {
        return Err(AppError::acesso_negado());
    }
    Ok(())
}

fn operacao_protegida() -> AppError {
    AppError::regra("ERR_OPERACAO_PROTEGIDA")
}

fn permitir_se(permitido: bool) -> Result<(), AppError> {
    permitido.then_some(()).ok_or_else(operacao_protegida)
}

/// Ninguém inativa nem anonimiza a si mesmo (design D3).
async fn alvo_de_desligamento(
    repo: &SqlMembroRepository<'_>,
    ctx: &RequestContext,
    id: Uuid,
) -> Result<Situacao, AppError> {
    let situacao = alvo_editavel(repo, ctx.church_id, id).await?;
    permitir_se(id != ctx.user_id)?;
    proteger_admin(ctx, situacao.perfil)?;
    Ok(situacao)
}

pub struct CadastrarMembroUseCase<'a> {
    pub state: &'a AppState,
}

impl CadastrarMembroUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        entrada: &MembroEntrada,
        consentimento_versao: Option<&str>,
    ) -> Result<Uuid, AppError> {
        let agora = self.state.clock.now_utc();
        let termo = TermoConsentimento::aceitar(consentimento_versao, agora)?;
        let dados = DadosMembro::validar(entrada, Perfil::Membro, Vinculo::Membro, agora)?;
        if dados.perfil != Perfil::Membro && ctx.perfil != Perfil::Admin {
            return Err(AppError::acesso_negado());
        }
        let id = self.state.ids.uuid_v7();
        repositorio(self.state)
            .criar(ctx.church_id, id, &dados, &termo)
            .await?;
        Ok(id)
    }
}

pub struct AtualizarMembroUseCase<'a> {
    pub state: &'a AppState,
}

impl AtualizarMembroUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &MembroEntrada,
    ) -> Result<(), AppError> {
        let repo = repositorio(self.state);
        let atual = alvo_editavel(&repo, ctx.church_id, id).await?;
        proteger_admin(ctx, atual.perfil)?;
        let agora = self.state.clock.now_utc();
        let dados = DadosMembro::validar(entrada, atual.perfil, atual.vinculo, agora)?;
        if dados.perfil != atual.perfil && ctx.perfil != Perfil::Admin {
            return Err(AppError::acesso_negado());
        }
        permitir_se(
            repo.atualizar(ctx.church_id, id, &dados, &fmt_utc(agora))
                .await?,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaginaMembros {
    pub itens: Vec<MembroResumo>,
    pub total: i64,
}

pub struct PesquisarMembrosUseCase<'a> {
    pub state: &'a AppState,
}

impl PesquisarMembrosUseCase<'_> {
    /// Não retorna CPF completo nem telefone, portanto não audita.
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
        filtro: &Filtro,
        limite: i64,
        offset: i64,
    ) -> Result<PaginaMembros, AppError> {
        let (itens, total) = repositorio(self.state)
            .pesquisar(alcance(ctx, escopo), filtro, limite, offset)
            .await?;
        Ok(PaginaMembros { itens, total })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ficha {
    Completa(Box<(MembroCompleto, Vinculos)>),
    Basica(MembroBasico),
}

pub struct DetalharMembroUseCase<'a> {
    pub state: &'a AppState,
}

impl DetalharMembroUseCase<'_> {
    /// `escopo` é o de `MembroListar`; `sensivel`, o de `MembroVerSensivel`.
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
        sensivel: Escopo,
        id: Uuid,
    ) -> Result<Ficha, AppError> {
        let repo = repositorio(self.state);
        let completa = sensivel == Escopo::Global || id == ctx.user_id;
        let ficha = if completa {
            repo.ficha_auditada(&acesso(self.state, ctx, id))
                .await?
                .map(|f| Ficha::Completa(Box::new(f)))
        } else {
            repo.basico(alcance(ctx, escopo), id)
                .await?
                .map(Ficha::Basica)
        };
        ficha.ok_or_else(AppError::nao_encontrado)
    }
}

pub struct InativarMembroUseCase<'a> {
    pub state: &'a AppState,
}

impl InativarMembroUseCase<'_> {
    /// Repetir a inativação não recalcula a retenção.
    pub async fn executar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        let repo = repositorio(self.state);
        let atual = alvo_de_desligamento(&repo, ctx, id).await?;
        if !atual.ativo {
            return Ok(());
        }
        let agora = self.state.clock.now_utc();
        let retencao = atual.vinculo.retencao_ate(agora);
        permitir_se(
            repo.inativar(ctx.church_id, id, &retencao, &fmt_utc(agora))
                .await?,
        )
    }
}

pub struct ReativarMembroUseCase<'a> {
    pub state: &'a AppState,
}

impl ReativarMembroUseCase<'_> {
    pub async fn executar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        let repo = repositorio(self.state);
        let atual = alvo_editavel(&repo, ctx.church_id, id).await?;
        proteger_admin(ctx, atual.perfil)?;
        let agora = fmt_utc(self.state.clock.now_utc());
        repo.reativar(ctx.church_id, id, &agora).await
    }
}

pub struct AnonimizarMembroUseCase<'a> {
    pub state: &'a AppState,
}

impl AnonimizarMembroUseCase<'_> {
    pub async fn executar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        let repo = repositorio(self.state);
        alvo_de_desligamento(&repo, ctx, id).await?;
        let agora = fmt_utc(self.state.clock.now_utc());
        permitir_se(repo.anonimizar(ctx.church_id, id, &agora).await?)
    }
}

pub struct ExportarDadosLgpdUseCase<'a> {
    pub state: &'a AppState,
}

impl ExportarDadosLgpdUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        escopo: Escopo,
        id: Uuid,
    ) -> Result<Exportacao, AppError> {
        if escopo != Escopo::Global && id != ctx.user_id {
            return Err(AppError::nao_encontrado());
        }
        repositorio(self.state)
            .exportar_auditado(&acesso(self.state, ctx, id))
            .await?
            .ok_or_else(AppError::nao_encontrado)
    }
}

/// Anonimização por retenção vencida (PRD F6). Executar de novo não altera nada.
pub async fn rotina_diaria(state: &AppState) -> Result<u64, AppError> {
    let agora = fmt_utc(state.clock.now_utc());
    repositorio(state)
        .anonimizar_vencidos(state.config.church_id, &agora)
        .await
}

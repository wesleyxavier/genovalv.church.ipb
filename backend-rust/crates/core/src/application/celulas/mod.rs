//! Casos de uso de células (spec `celulas`). O escopo `SuaCelula` restringe às células
//! lideradas pelo usuário; o que está fora responde 404.

use uuid::Uuid;

use super::AppState;
use crate::domain::celulas::{
    Alcance, Celula, CelulaDetalhe, CelulaEntrada, DadosCelula, DadosReuniao, Reuniao,
    ReuniaoEntrada,
};
use crate::domain::rbac::Escopo;
use crate::domain::shared::{AppError, FieldError, RequestContext, fmt_utc};
use crate::infrastructure::sql::celulas::{Gravacao, SqlCelulaRepository};

fn repositorio(state: &AppState) -> SqlCelulaRepository<'_> {
    SqlCelulaRepository {
        db: state.db.as_ref(),
    }
}

fn alcance(ctx: &RequestContext, escopo: Escopo) -> Alcance {
    Alcance {
        church_id: ctx.church_id,
        lider: (escopo != Escopo::Global).then_some(ctx.user_id),
    }
}

fn lider_invalido() -> AppError {
    AppError::validacao(vec![FieldError::new("lider_id", "ERR_LIDER_INVALIDO")])
}

fn resolver(gravacao: Gravacao) -> Result<(), AppError> {
    match gravacao {
        Gravacao::Gravada => Ok(()),
        Gravacao::DataRepetida => Err(AppError::conflito("ERR_REUNIAO_DUPLICADA")),
        Gravacao::Inexistente => Err(AppError::nao_encontrado()),
    }
}

/// Consulta, limitada ao alcance de quem pede.
pub struct ConsultarCelulasUseCase<'a> {
    pub state: &'a AppState,
    pub escopo: Escopo,
}

impl ConsultarCelulasUseCase<'_> {
    pub async fn listar(&self, ctx: &RequestContext) -> Result<Vec<Celula>, AppError> {
        repositorio(self.state)
            .celulas(alcance(ctx, self.escopo))
            .await
    }

    pub async fn detalhar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
    ) -> Result<CelulaDetalhe, AppError> {
        repositorio(self.state)
            .celula(alcance(ctx, self.escopo), id)
            .await?
            .ok_or_else(AppError::nao_encontrado)
    }

    pub async fn reunioes(
        &self,
        ctx: &RequestContext,
        celula_id: Uuid,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Reuniao>, i64), AppError> {
        self.detalhar(ctx, celula_id).await?;
        repositorio(self.state)
            .reunioes(ctx.church_id, celula_id, limite, offset)
            .await
    }
}

/// Cadastro e participantes (Admin e Secretaria).
pub struct GerenciarCelulasUseCase<'a> {
    pub state: &'a AppState,
}

impl GerenciarCelulasUseCase<'_> {
    async fn existente(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        ConsultarCelulasUseCase {
            state: self.state,
            escopo: Escopo::Global,
        }
        .detalhar(ctx, id)
        .await
        .map(drop)
    }

    pub async fn criar(
        &self,
        ctx: &RequestContext,
        entrada: &CelulaEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosCelula::validar(entrada)?;
        let id = self.state.ids.uuid_v7();
        let agora = fmt_utc(self.state.clock.now_utc());
        let criada = repositorio(self.state)
            .criar(ctx.church_id, id, &dados, &agora)
            .await?;
        criada.then_some(id).ok_or_else(lider_invalido)
    }

    pub async fn atualizar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &CelulaEntrada,
    ) -> Result<(), AppError> {
        let dados = DadosCelula::validar(entrada)?;
        self.existente(ctx, id).await?;
        let agora = fmt_utc(self.state.clock.now_utc());
        let salva = repositorio(self.state)
            .atualizar(ctx.church_id, id, &dados, &agora)
            .await?;
        salva.then_some(()).ok_or_else(lider_invalido)
    }

    pub async fn adicionar(
        &self,
        ctx: &RequestContext,
        celula_id: Uuid,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        self.existente(ctx, celula_id).await?;
        let agora = fmt_utc(self.state.clock.now_utc());
        let adicionado = repositorio(self.state)
            .adicionar(ctx.church_id, celula_id, membro_id, &agora)
            .await?;
        adicionado
            .then_some(())
            .ok_or_else(|| AppError::regra("ERR_PARTICIPANTE_INVALIDO"))
    }

    pub async fn remover(
        &self,
        ctx: &RequestContext,
        celula_id: Uuid,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        self.existente(ctx, celula_id).await?;
        repositorio(self.state)
            .remover(ctx.church_id, celula_id, membro_id)
            .await
    }
}

/// Registro e correção da reunião semanal. Não gera lançamento financeiro (design D21).
pub struct ReuniaoUseCase<'a> {
    pub state: &'a AppState,
    pub escopo: Escopo,
}

impl ReuniaoUseCase<'_> {
    async fn validar(
        &self,
        ctx: &RequestContext,
        celula_id: Uuid,
        entrada: &ReuniaoEntrada,
    ) -> Result<DadosReuniao, AppError> {
        let dados = DadosReuniao::validar(entrada, self.state.clock.now_utc())?;
        let detalhe = ConsultarCelulasUseCase {
            state: self.state,
            escopo: self.escopo,
        }
        .detalhar(ctx, celula_id)
        .await?;
        if !detalhe.celula.ativa {
            return Err(AppError::regra("ERR_CELULA_INATIVA"));
        }
        Ok(dados)
    }

    pub async fn registrar(
        &self,
        ctx: &RequestContext,
        celula_id: Uuid,
        entrada: &ReuniaoEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = self.validar(ctx, celula_id, entrada).await?;
        let id = self.state.ids.uuid_v7();
        let agora = fmt_utc(self.state.clock.now_utc());
        let gravacao = repositorio(self.state)
            .registrar(ctx.church_id, celula_id, id, &dados, ctx.user_id, &agora)
            .await?;
        resolver(gravacao)?;
        Ok(id)
    }

    pub async fn corrigir(
        &self,
        ctx: &RequestContext,
        celula_id: Uuid,
        id: Uuid,
        entrada: &ReuniaoEntrada,
    ) -> Result<(), AppError> {
        let dados = self.validar(ctx, celula_id, entrada).await?;
        let gravacao = repositorio(self.state)
            .corrigir(ctx.church_id, celula_id, id, &dados)
            .await?;
        resolver(gravacao)
    }
}

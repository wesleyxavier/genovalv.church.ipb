//! Usuários, histórico, relatórios e configurações (spec `administracao`).

use chrono::Duration;
use uuid::Uuid;

use super::AppState;
use crate::domain::administracao::{DadosIgreja, IgrejaEntrada};
use crate::domain::eventos::limites_do_mes;
use crate::domain::rbac::{Acao, Escopo, Perfil, PermissaoPolicy};
use crate::domain::shared::{AppError, Competencia, FieldError, RequestContext, fmt_utc};
use crate::infrastructure::sql::administracao::{self as sql, FiltroUsuarios, Registro, Usuario};
use crate::infrastructure::sql::auth as auth_sql;
use crate::infrastructure::sql::eventos::{self, Evento, Visao};

/// Períodos do histórico, em dias.
const PERIODOS: [i64; 4] = [7, 30, 90, 365];

fn invalido(campo: &str, codigo: &'static str) -> AppError {
    AppError::validacao(vec![FieldError::new(campo, codigo)])
}

pub async fn usuarios(
    state: &AppState,
    ctx: &RequestContext,
    filtro: &FiltroUsuarios,
    limite: i64,
    offset: i64,
) -> Result<(Vec<Usuario>, i64), AppError> {
    let agora = fmt_utc(state.clock.now_utc());
    sql::usuarios(
        state.db.as_ref(),
        ctx.church_id,
        filtro,
        &agora,
        limite,
        offset,
    )
    .await
}

fn protegida() -> AppError {
    AppError::regra("ERR_OPERACAO_PROTEGIDA")
}

/// Ações do Admin sobre o acesso de outra pessoa. Ninguém age sobre si mesmo.
pub struct ManterUsuarioUseCase<'a> {
    pub state: &'a AppState,
}

impl ManterUsuarioUseCase<'_> {
    async fn alvo(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        if !sql::usuario_ativo(self.state.db.as_ref(), ctx.church_id, id).await? {
            return Err(AppError::nao_encontrado());
        }
        (id != ctx.user_id).then_some(()).ok_or_else(protegida)
    }

    pub async fn mudar_perfil(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        perfil: &str,
    ) -> Result<(), AppError> {
        let perfil =
            Perfil::parse(perfil).ok_or_else(|| invalido("perfil", "ERR_PERFIL_INVALIDO"))?;
        self.alvo(ctx, id).await?;
        let agora = fmt_utc(self.state.clock.now_utc());
        sql::mudar_perfil(
            self.state.db.as_ref(),
            ctx.church_id,
            id,
            perfil.as_str(),
            &agora,
        )
        .await?
        .then_some(())
        .ok_or_else(protegida)
    }

    pub async fn bloquear(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.alvo(ctx, id).await?;
        let agora = fmt_utc(self.state.clock.now_utc());
        sql::bloquear(self.state.db.as_ref(), ctx.church_id, id, &agora)
            .await?
            .then_some(())
            .ok_or_else(protegida)
    }

    pub async fn desbloquear(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.alvo(ctx, id).await?;
        sql::desbloquear(self.state.db.as_ref(), ctx.church_id, id).await
    }

    pub async fn revogar_sessoes(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.alvo(ctx, id).await?;
        self.state
            .db
            .query(auth_sql::apagar_sessoes(ctx.church_id, id))
            .await?;
        Ok(())
    }
}

/// `dias`: 7, 30 (padrão), 90 ou 365.
pub async fn historico(
    state: &AppState,
    ctx: &RequestContext,
    dias: Option<&str>,
    autor: Option<&str>,
    limite: i64,
    offset: i64,
) -> Result<(Vec<Registro>, i64), AppError> {
    let dias = match dias {
        None => 30,
        Some(v) => v
            .parse()
            .ok()
            .filter(|d| PERIODOS.contains(d))
            .ok_or_else(|| invalido("dias", "ERR_VALOR_INVALIDO"))?,
    };
    let autor = autor
        .map(|v| Uuid::try_parse(v).map_err(|_| invalido("usuario", "ERR_ID_INVALIDO")))
        .transpose()?;
    let desde = fmt_utc(state.clock.now_utc() - Duration::days(dias));
    sql::historico(
        state.db.as_ref(),
        ctx.church_id,
        &desde,
        autor,
        limite,
        offset,
    )
    .await
}

pub async fn autores(
    state: &AppState,
    ctx: &RequestContext,
) -> Result<Vec<(String, String)>, AppError> {
    sql::autores(state.db.as_ref(), ctx.church_id).await
}

#[derive(Debug)]
pub struct Relatorio {
    pub mes: String,
    pub membros: Vec<(String, i64)>,
    pub eventos: Vec<Evento>,
    /// `None` para quem não vê os lançamentos financeiros.
    pub contribuicoes: Option<Vec<(String, i64)>>,
}

pub async fn relatorio(
    state: &AppState,
    ctx: &RequestContext,
    mes: Option<&str>,
) -> Result<Relatorio, AppError> {
    let mes = match mes {
        None => Competencia::atual(state.clock.now_utc()),
        Some(v) => Competencia::parse(v).map_err(|_| invalido("mes", "ERR_VALOR_INVALIDO"))?,
    };
    let mes = mes.as_str().to_string();
    let (desde, ate) = limites_do_mes(&mes).ok_or_else(AppError::interno)?;
    let membros = sql::membros_ativos(state.db.as_ref(), ctx.church_id).await?;
    let visao = Visao {
        church_id: ctx.church_id,
        membro_id: ctx.user_id,
        gestao: false,
    };
    let eventos = eventos::do_mes(state.db.as_ref(), visao, &desde, &ate).await?;
    let ve_lancamentos =
        PermissaoPolicy::escopo(ctx.perfil, Acao::FinanceiroVerLancamentos) != Escopo::Negado;
    let contribuicoes = if ve_lancamentos {
        Some(sql::contribuicoes(state.db.as_ref(), ctx.church_id, &mes).await?)
    } else {
        None
    };
    Ok(Relatorio {
        mes,
        membros,
        eventos,
        contribuicoes,
    })
}

pub async fn igreja(
    state: &AppState,
    ctx: &RequestContext,
) -> Result<Option<DadosIgreja>, AppError> {
    sql::igreja(state.db.as_ref(), ctx.church_id).await
}

pub async fn gravar_igreja(
    state: &AppState,
    ctx: &RequestContext,
    entrada: &IgrejaEntrada,
) -> Result<(), AppError> {
    let dados = DadosIgreja::validar(entrada)?;
    sql::gravar_igreja(state.db.as_ref(), ctx.church_id, &dados).await
}

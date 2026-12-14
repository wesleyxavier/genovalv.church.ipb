//! Eventos e inscrições (spec `eventos`).

use uuid::Uuid;

use super::AppState;
use crate::domain::eventos::{DadosEvento, EventoEntrada, limites_do_mes};
use crate::domain::rbac::{Acao, Escopo, PermissaoPolicy};
use crate::domain::shared::{
    AppError, Competencia, FieldError, RequestContext, data_hora_sao_paulo, fmt_utc,
};
use crate::infrastructure::sql::auditoria::AcaoAuditada;
use crate::infrastructure::sql::eventos::{self as sql, Evento, Visao};

pub fn agora(state: &AppState) -> String {
    data_hora_sao_paulo(state.clock.now_utc())
}

/// Quem pode gerenciar também vê rascunhos e o total de inscritos.
pub fn gerencia(ctx: &RequestContext) -> bool {
    PermissaoPolicy::escopo(ctx.perfil, Acao::EventoGerenciar) != Escopo::Negado
}

fn visao(ctx: &RequestContext) -> Visao {
    Visao {
        church_id: ctx.church_id,
        membro_id: ctx.user_id,
        gestao: gerencia(ctx),
    }
}

pub struct ConsultarEventosUseCase<'a> {
    pub state: &'a AppState,
}

impl ConsultarEventosUseCase<'_> {
    /// Sem `mes`, o mês atual.
    pub async fn do_mes(
        &self,
        ctx: &RequestContext,
        mes: Option<&str>,
    ) -> Result<(String, Vec<Evento>), AppError> {
        let mes = match mes {
            Some(mes) => mes.to_string(),
            None => Competencia::atual(self.state.clock.now_utc())
                .as_str()
                .to_string(),
        };
        let (desde, ate) = limites_do_mes(&mes).ok_or_else(|| {
            AppError::validacao(vec![FieldError::new("mes", "ERR_VALOR_INVALIDO")])
        })?;
        let eventos = sql::do_mes(self.state.db.as_ref(), visao(ctx), &desde, &ate).await?;
        Ok((mes, eventos))
    }

    pub async fn obter(&self, ctx: &RequestContext, id: Uuid) -> Result<Evento, AppError> {
        sql::obter(self.state.db.as_ref(), visao(ctx), id)
            .await?
            .ok_or_else(AppError::nao_encontrado)
    }

    pub async fn minhas_inscricoes(
        &self,
        ctx: &RequestContext,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Evento>, i64), AppError> {
        let agora = agora(self.state);
        sql::inscricoes(self.state.db.as_ref(), visao(ctx), &agora, limite, offset).await
    }
}

pub struct ManterEventoUseCase<'a> {
    pub state: &'a AppState,
}

impl ManterEventoUseCase<'_> {
    fn auditoria<'e>(
        &self,
        ctx: &RequestContext,
        acao: &'e str,
        id: Uuid,
        em: &'e str,
    ) -> AcaoAuditada<'e> {
        AcaoAuditada {
            id: self.state.ids.uuid_v7(),
            church_id: ctx.church_id,
            ator: ctx.user_id,
            acao,
            entidade: "evento",
            entidade_id: id,
            em,
        }
    }

    pub async fn criar(
        &self,
        ctx: &RequestContext,
        entrada: &EventoEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosEvento::validar(entrada)?;
        let id = self.state.ids.uuid_v7();
        let em = fmt_utc(self.state.clock.now_utc());
        let estado = if entrada.publicar {
            "PUBLICADO"
        } else {
            "RASCUNHO"
        };
        let auditoria = self.auditoria(ctx, "evento.criar", id, &em);
        sql::criar(self.state.db.as_ref(), &dados, estado, auditoria).await?;
        Ok(id)
    }

    async fn existente(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        ConsultarEventosUseCase { state: self.state }
            .obter(ctx, id)
            .await
            .map(|_| ())
    }

    pub async fn atualizar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &EventoEntrada,
    ) -> Result<(), AppError> {
        self.existente(ctx, id).await?;
        let dados = DadosEvento::validar(entrada)?;
        let em = fmt_utc(self.state.clock.now_utc());
        let auditoria = self.auditoria(ctx, "evento.editar", id, &em);
        let gravado = sql::atualizar(self.state.db.as_ref(), &dados, auditoria).await?;
        gravado.then_some(()).ok_or_else(estado_invalido)
    }

    pub async fn publicar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.mudar_estado(ctx, id, ["RASCUNHO", "PUBLICADO"], "evento.publicar")
            .await
    }

    /// Só o publicado é cancelado: rascunho não passa a aparecer na agenda.
    pub async fn cancelar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.mudar_estado(ctx, id, ["PUBLICADO", "CANCELADO"], "evento.cancelar")
            .await
    }

    async fn mudar_estado(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        [de, para]: [&str; 2],
        acao: &str,
    ) -> Result<(), AppError> {
        self.existente(ctx, id).await?;
        let em = fmt_utc(self.state.clock.now_utc());
        let auditoria = self.auditoria(ctx, acao, id, &em);
        let mudou = sql::mudar_estado(self.state.db.as_ref(), de, para, auditoria).await?;
        mudou.then_some(()).ok_or_else(estado_invalido)
    }
}

fn estado_invalido() -> AppError {
    AppError::conflito("ERR_EVENTO_ESTADO")
}

pub struct InscricaoUseCase<'a> {
    pub state: &'a AppState,
}

impl InscricaoUseCase<'_> {
    /// Somente em evento publicado que ainda não terminou. Vale para os dois sentidos.
    async fn aberto(&self, ctx: &RequestContext, id: Uuid) -> Result<String, AppError> {
        let evento = ConsultarEventosUseCase { state: self.state }
            .obter(ctx, id)
            .await?;
        let agora = agora(self.state);
        match evento.estado.as_str() {
            "PUBLICADO" if evento.fim >= agora => Ok(agora),
            "PUBLICADO" => Err(AppError::regra("ERR_EVENTO_ENCERRADO")),
            "CANCELADO" => Err(AppError::regra("ERR_EVENTO_CANCELADO")),
            _ => Err(AppError::regra("ERR_EVENTO_NAO_PUBLICADO")),
        }
    }

    pub async fn inscrever(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        let agora = self.aberto(ctx, id).await?;
        let em = fmt_utc(self.state.clock.now_utc());
        sql::inscrever(self.state.db.as_ref(), visao(ctx), id, &agora, &em).await
    }

    pub async fn cancelar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.aberto(ctx, id).await?;
        sql::cancelar_inscricao(self.state.db.as_ref(), visao(ctx), id).await
    }
}

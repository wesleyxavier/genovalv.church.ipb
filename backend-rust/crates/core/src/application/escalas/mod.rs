//! Casos de uso de escalas (spec `escalas`). Quem tem escopo `SeuMinisterio` age somente nos
//! ministérios que lidera: fora deles, criar responde 403 e alterar responde 404.

use chrono::Duration;
use serde::Serialize;
use uuid::Uuid;

use super::AppState;
use crate::domain::escalas::{
    AlteracaoEntrada, Candidato, ConflitoEscalaPolicy, Culto, CultoEntrada, DadosCulto, DadosItem,
    Filtro, ItemEntrada, Ministerio, Papel, validar_ministerio,
};
use crate::domain::rbac::Escopo;
use crate::domain::shared::{AppError, RequestContext, fmt_utc, hoje_sao_paulo};
use crate::infrastructure::sql::escalas::{Escrita, ItemGravado, SqlEscalaRepository};

/// Janela do pacote offline: a semana que passou e os próximos cultos.
const DIAS_ANTERIORES_NO_PACOTE: i64 = 7;
const CULTOS_NO_PACOTE: i64 = 60;

fn repositorio(state: &AppState) -> SqlEscalaRepository<'_> {
    SqlEscalaRepository {
        db: state.db.as_ref(),
    }
}

fn agora(state: &AppState) -> String {
    fmt_utc(state.clock.now_utc())
}

fn resolver(escrita: Escrita, recusa: AppError) -> Result<(), AppError> {
    match escrita {
        Escrita::Gravada => Ok(()),
        Escrita::Conflito(conflito) => Err(ConflitoEscalaPolicy::erro(&conflito)),
        Escrita::Recusada => Err(recusa),
    }
}

fn pessoa_invalida() -> AppError {
    AppError::regra("ERR_ESCALADO_INVALIDO")
}

pub struct CultosUseCase<'a> {
    pub state: &'a AppState,
}

impl CultosUseCase<'_> {
    /// `anteriores`: cultos passados, do mais recente para o mais antigo.
    pub async fn listar(
        &self,
        ctx: &RequestContext,
        anteriores: bool,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Culto>, i64), AppError> {
        let hoje = hoje_sao_paulo(self.state.clock.now_utc());
        let filtro = if anteriores {
            Filtro::Antes(&hoje)
        } else {
            Filtro::Desde(&hoje)
        };
        repositorio(self.state)
            .cultos(ctx.church_id, filtro, limite, offset)
            .await
    }

    pub async fn obter(&self, ctx: &RequestContext, id: Uuid) -> Result<Culto, AppError> {
        let (mut cultos, _) = repositorio(self.state)
            .cultos(ctx.church_id, Filtro::Um(id), 1, 0)
            .await?;
        cultos.pop().ok_or_else(AppError::nao_encontrado)
    }

    pub async fn criar(
        &self,
        ctx: &RequestContext,
        entrada: &CultoEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosCulto::validar(entrada)?;
        let id = self.state.ids.uuid_v7();
        repositorio(self.state)
            .criar_culto(ctx.church_id, id, &dados, &agora(self.state))
            .await?;
        Ok(id)
    }

    pub async fn atualizar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &CultoEntrada,
    ) -> Result<(), AppError> {
        let dados = DadosCulto::validar(entrada)?;
        let repo = repositorio(self.state);
        let escrita = repo.atualizar_culto(ctx.church_id, id, &dados).await?;
        resolver(escrita, AppError::nao_encontrado())
    }

    pub async fn excluir(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        let repo = repositorio(self.state);
        if repo.excluir_culto(ctx.church_id, id).await? {
            return Ok(());
        }
        if repo.existe_culto(ctx.church_id, id).await? {
            return Err(AppError::conflito("ERR_CULTO_COM_ESCALA"));
        }
        Err(AppError::nao_encontrado())
    }
}

#[derive(Debug, Serialize)]
pub struct PacoteOffline {
    pub gerado_em: String,
    pub hoje: String,
    pub cultos: Vec<Culto>,
}

pub struct PacoteOfflineUseCase<'a> {
    pub state: &'a AppState,
}

impl PacoteOfflineUseCase<'_> {
    pub async fn executar(&self, ctx: &RequestContext) -> Result<PacoteOffline, AppError> {
        let instante = self.state.clock.now_utc();
        let desde = hoje_sao_paulo(instante - Duration::days(DIAS_ANTERIORES_NO_PACOTE));
        let (cultos, _) = repositorio(self.state)
            .cultos(ctx.church_id, Filtro::Desde(&desde), CULTOS_NO_PACOTE, 0)
            .await?;
        Ok(PacoteOffline {
            gerado_em: fmt_utc(instante),
            hoje: hoje_sao_paulo(instante),
            cultos,
        })
    }
}

/// Gestão dos itens de um culto.
pub struct EscalasUseCase<'a> {
    pub state: &'a AppState,
    pub escopo: Escopo,
}

impl EscalasUseCase<'_> {
    async fn gere(&self, ctx: &RequestContext, ministerio: &str) -> Result<bool, AppError> {
        if self.escopo == Escopo::Global {
            return Ok(true);
        }
        repositorio(self.state)
            .lidera(ctx.church_id, ministerio, ctx.user_id)
            .await
    }

    async fn exigir(&self, ctx: &RequestContext, ministerio: &str) -> Result<(), AppError> {
        if self.gere(ctx, ministerio).await? {
            Ok(())
        } else {
            Err(AppError::acesso_negado())
        }
    }

    /// Item fora do alcance do líder não existe para ele.
    async fn item(&self, ctx: &RequestContext, id: Uuid) -> Result<ItemGravado, AppError> {
        let item = repositorio(self.state)
            .item(ctx.church_id, id)
            .await?
            .ok_or_else(AppError::nao_encontrado)?;
        if self.gere(ctx, &item.ministerio).await? {
            Ok(item)
        } else {
            Err(AppError::nao_encontrado())
        }
    }

    pub async fn escalar(
        &self,
        ctx: &RequestContext,
        culto_id: Uuid,
        entrada: &ItemEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosItem::validar(entrada)?;
        self.exigir(ctx, &dados.ministerio).await?;
        let repo = repositorio(self.state);
        if !repo.existe_culto(ctx.church_id, culto_id).await? {
            return Err(AppError::nao_encontrado());
        }
        let id = self.state.ids.uuid_v7();
        let escrita = repo
            .inserir_item(ctx.church_id, culto_id, id, &dados, &agora(self.state))
            .await?;
        resolver(escrita, pessoa_invalida())?;
        Ok(id)
    }

    /// Ministério, função e confirmação. Campo ausente mantém o gravado.
    pub async fn alterar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &AlteracaoEntrada,
    ) -> Result<(), AppError> {
        let mut item = self.item(ctx, id).await?;
        let dados = DadosItem::validar(&ItemEntrada {
            ministerio: entrada.ministerio.clone().unwrap_or(item.ministerio),
            funcao: entrada.funcao.clone().unwrap_or(item.funcao),
            membro_id: item.membro_id.clone(),
        })?;
        self.exigir(ctx, &dados.ministerio).await?;
        item.ministerio = dados.ministerio;
        item.funcao = dados.funcao;
        item.confirmado = entrada.confirmado.unwrap_or(item.confirmado);
        repositorio(self.state)
            .atualizar_item(ctx.church_id, id, &item, &agora(self.state))
            .await
    }

    pub async fn substituir(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        membro_id: &str,
    ) -> Result<(), AppError> {
        let membro = Uuid::try_parse(membro_id).map_err(|_| pessoa_invalida())?;
        let item = self.item(ctx, id).await?;
        if item.membro_id == membro.to_string() {
            return Err(AppError::regra("ERR_SUBSTITUTO_IGUAL"));
        }
        let escrita = repositorio(self.state)
            .substituir(
                ctx.church_id,
                id,
                &item.culto_id,
                membro,
                &agora(self.state),
            )
            .await?;
        resolver(escrita, pessoa_invalida())
    }

    pub async fn remover(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.item(ctx, id).await?;
        repositorio(self.state)
            .remover_item(ctx.church_id, id)
            .await
    }

    pub async fn candidatos(
        &self,
        ctx: &RequestContext,
        culto_id: Uuid,
        ministerio: &str,
    ) -> Result<Vec<Candidato>, AppError> {
        let ministerio = validar_ministerio(ministerio)?;
        self.exigir(ctx, &ministerio).await?;
        let culto = CultosUseCase { state: self.state }
            .obter(ctx, culto_id)
            .await?;
        let somente = (self.escopo != Escopo::Global).then_some(ctx.user_id);
        let (mut pessoas, ocupacoes) = repositorio(self.state)
            .candidatos(ctx.church_id, culto_id, &ministerio, somente)
            .await?;
        let horario = (culto.horario_inicio.as_str(), culto.horario_fim.as_str());
        for pessoa in &mut pessoas {
            pessoa.ocupado = ocupacoes
                .iter()
                .find(|o| {
                    o.membro_id == pessoa.membro_id
                        && ConflitoEscalaPolicy::sobrepoem(
                            horario,
                            (&o.horario_inicio, &o.horario_fim),
                        )
                })
                .map(|o| o.ministerio.clone());
        }
        Ok(pessoas)
    }

    pub async fn ministerios(&self, ctx: &RequestContext) -> Result<Vec<Ministerio>, AppError> {
        let lider = (self.escopo != Escopo::Global).then_some(ctx.user_id);
        repositorio(self.state)
            .ministerios(ctx.church_id, lider)
            .await
    }
}

/// Líderes e equipe de cada ministério (Admin e Secretaria).
pub struct VinculosUseCase<'a> {
    pub state: &'a AppState,
}

impl VinculosUseCase<'_> {
    pub async fn vincular(
        &self,
        ctx: &RequestContext,
        ministerio: &str,
        papel: Papel,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        let ministerio = validar_ministerio(ministerio)?;
        let vinculado = repositorio(self.state)
            .vincular(
                ctx.church_id,
                &ministerio,
                papel,
                membro_id,
                &agora(self.state),
            )
            .await?;
        vinculado.then_some(()).ok_or_else(pessoa_invalida)
    }

    pub async fn desvincular(
        &self,
        ctx: &RequestContext,
        ministerio: &str,
        papel: Papel,
        membro_id: Uuid,
    ) -> Result<(), AppError> {
        let ministerio = validar_ministerio(ministerio)?;
        repositorio(self.state)
            .desvincular(ctx.church_id, &ministerio, papel, membro_id)
            .await
    }
}

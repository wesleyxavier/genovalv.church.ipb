//! Comunicados (spec `comunicados`).

use chrono::Duration;
use uuid::Uuid;

use super::AppState;
use super::ports::PresignedUrl;
use crate::domain::comunicados::{
    ComunicadoEntrada, DadosComunicado, ImagemEntrada, MAX_IMAGEM_BYTES, extensao_da_imagem,
    prefixo_imagens,
};
use crate::domain::rbac::{Acao, Escopo, PermissaoPolicy};
use crate::domain::shared::{AppError, FieldError, RequestContext, fmt_utc, hoje_sao_paulo};
use crate::infrastructure::sql::auditoria::AcaoAuditada;
use crate::infrastructure::sql::comunicados::{self as sql, Comunicado, Visao};

/// Validade das URLs assinadas (PRD §6.2).
const TTL_URL_SEGUNDOS: u32 = 300;
/// Teto de remoções por execução do Cron (limite de subrequests do plano Free).
const MAX_ORFAOS_POR_ROTINA: usize = 20;

pub fn hoje(state: &AppState) -> String {
    hoje_sao_paulo(state.clock.now_utc())
}

/// Quem pode gerenciar também vê rascunhos, agendados, expirados e retirados.
pub fn gerencia(ctx: &RequestContext) -> bool {
    PermissaoPolicy::escopo(ctx.perfil, Acao::ComunicadoGerenciar) != Escopo::Negado
}

pub struct ConsultarComunicadosUseCase<'a> {
    pub state: &'a AppState,
}

impl ConsultarComunicadosUseCase<'_> {
    pub async fn listar(
        &self,
        ctx: &RequestContext,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Comunicado>, i64), AppError> {
        let hoje = hoje(self.state);
        let visao = Visao {
            church_id: ctx.church_id,
            gestao: gerencia(ctx),
            hoje: &hoje,
        };
        sql::listar(self.state.db.as_ref(), visao, limite, offset).await
    }

    /// O que a pessoa não pode ver responde 404.
    pub async fn obter(
        &self,
        ctx: &RequestContext,
        id: Uuid,
    ) -> Result<(Comunicado, Option<PresignedUrl>), AppError> {
        let hoje = hoje(self.state);
        let visao = Visao {
            church_id: ctx.church_id,
            gestao: gerencia(ctx),
            hoje: &hoje,
        };
        let comunicado = sql::obter(self.state.db.as_ref(), visao, id)
            .await?
            .ok_or_else(AppError::nao_encontrado)?;
        let imagem = match &comunicado.imagem_key {
            Some(key) => Some(
                self.state
                    .storage
                    .presign_get(key, TTL_URL_SEGUNDOS)
                    .await?,
            ),
            None => None,
        };
        Ok((comunicado, imagem))
    }
}

pub struct ManterComunicadoUseCase<'a> {
    pub state: &'a AppState,
}

impl ManterComunicadoUseCase<'_> {
    /// A imagem precisa ser da igreja e ter sido enviada.
    async fn conferir_imagem(
        &self,
        ctx: &RequestContext,
        key: Option<&str>,
    ) -> Result<(), AppError> {
        let Some(key) = key else {
            return Ok(());
        };
        let recusa = || AppError::validacao(vec![FieldError::new("imagem", "ERR_IMAGEM_INVALIDA")]);
        if !key.starts_with(&prefixo_imagens(ctx.church_id)) {
            return Err(recusa());
        }
        let valida = self.state.storage.head(key).await?.is_some_and(|meta| {
            meta.size <= MAX_IMAGEM_BYTES && extensao_da_imagem(&meta.content_type).is_some()
        });
        valida.then_some(()).ok_or_else(recusa)
    }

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
            entidade: "comunicado",
            entidade_id: id,
            em,
        }
    }

    /// Registro como quem gerencia o vê; 404 quando não existe.
    async fn atual(&self, ctx: &RequestContext, id: Uuid) -> Result<Comunicado, AppError> {
        let hoje = hoje(self.state);
        let visao = Visao {
            church_id: ctx.church_id,
            gestao: true,
            hoje: &hoje,
        };
        sql::obter(self.state.db.as_ref(), visao, id)
            .await?
            .ok_or_else(AppError::nao_encontrado)
    }

    pub async fn criar(
        &self,
        ctx: &RequestContext,
        entrada: &ComunicadoEntrada,
    ) -> Result<Uuid, AppError> {
        let hoje = hoje(self.state);
        let padrao = entrada.publicar.then(|| hoje.clone());
        let dados = DadosComunicado::validar(entrada, &hoje, padrao)?;
        if entrada.publicar && dados.expira_em.as_ref().is_some_and(|d| *d < hoje) {
            return Err(validade_vencida());
        }
        self.conferir_imagem(ctx, dados.imagem_key.as_deref())
            .await?;
        let id = self.state.ids.uuid_v7();
        let em = fmt_utc(self.state.clock.now_utc());
        let estado = if entrada.publicar {
            "PUBLICADO"
        } else {
            "RASCUNHO"
        };
        let auditoria = self.auditoria(ctx, "comunicado.criar", id, &em);
        sql::criar(self.state.db.as_ref(), &dados, estado, auditoria).await?;
        Ok(id)
    }

    pub async fn atualizar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &ComunicadoEntrada,
    ) -> Result<(), AppError> {
        let atual = self.atual(ctx, id).await?;
        // Publicado não fica sem data.
        let padrao = (atual.estado == "PUBLICADO")
            .then_some(atual.publica_em)
            .flatten();
        let dados = DadosComunicado::validar(entrada, &hoje(self.state), padrao)?;
        if dados.imagem_key != atual.imagem_key {
            self.conferir_imagem(ctx, dados.imagem_key.as_deref())
                .await?;
        }
        let em = fmt_utc(self.state.clock.now_utc());
        let auditoria = self.auditoria(ctx, "comunicado.editar", id, &em);
        sql::atualizar(self.state.db.as_ref(), &dados, auditoria).await
    }

    pub async fn publicar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        let atual = self.atual(ctx, id).await?;
        let hoje = hoje(self.state);
        if atual.expira_em.is_some_and(|d| d < hoje) {
            return Err(validade_vencida());
        }
        self.mudar_estado(ctx, id, true, "comunicado.publicar")
            .await
    }

    pub async fn retirar(&self, ctx: &RequestContext, id: Uuid) -> Result<(), AppError> {
        self.atual(ctx, id).await?;
        self.mudar_estado(ctx, id, false, "comunicado.retirar")
            .await
    }

    async fn mudar_estado(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        publicar: bool,
        acao: &str,
    ) -> Result<(), AppError> {
        let em = fmt_utc(self.state.clock.now_utc());
        let auditoria = self.auditoria(ctx, acao, id, &em);
        let hoje = hoje(self.state);
        let mudou = sql::mudar_estado(self.state.db.as_ref(), publicar, &hoje, auditoria).await?;
        mudou
            .then_some(())
            .ok_or_else(|| AppError::conflito("ERR_COMUNICADO_ESTADO"))
    }

    /// Devolve a chave gerada pelo servidor e a URL de envio.
    pub async fn url_imagem(
        &self,
        ctx: &RequestContext,
        entrada: &ImagemEntrada,
    ) -> Result<(String, PresignedUrl), AppError> {
        let extensao = entrada.validar()?;
        let key = format!(
            "{}{}.{extensao}",
            prefixo_imagens(ctx.church_id),
            self.state.ids.uuid_v7()
        );
        let url = self
            .state
            .storage
            .presign_put(
                &key,
                &entrada.content_type,
                entrada.tamanho_bytes,
                TTL_URL_SEGUNDOS,
            )
            .await?;
        Ok((key, url))
    }
}

fn validade_vencida() -> AppError {
    AppError::validacao(vec![FieldError::new("validade", "ERR_VALIDADE_INVALIDA")])
}

/// Remove imagens enviadas há mais de 24 horas que nenhum comunicado usa.
pub async fn rotina_diaria(state: &AppState) -> Result<u64, AppError> {
    let church_id = state.config.church_id;
    let limite = state.clock.now_utc() - Duration::hours(24);
    let antigas: Vec<String> = state
        .storage
        .list(&prefixo_imagens(church_id))
        .await?
        .into_iter()
        .filter(|meta| meta.uploaded_at < limite)
        .map(|meta| meta.key)
        .collect();
    if antigas.is_empty() {
        return Ok(0);
    }
    let usadas = sql::imagens_usadas(state.db.as_ref(), church_id).await?;
    let mut removidas = 0;
    for key in antigas
        .iter()
        .filter(|key| !usadas.contains(key))
        .take(MAX_ORFAOS_POR_ROTINA)
    {
        state.storage.delete(key).await?;
        removidas += 1;
    }
    Ok(removidas)
}

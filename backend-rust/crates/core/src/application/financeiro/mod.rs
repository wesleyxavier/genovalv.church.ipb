//! Casos de uso do financeiro (spec `financeiro`).

use chrono::Duration;
use uuid::Uuid;

use super::AppState;
use super::ports::PresignedUrl;
use crate::domain::financeiro::{
    Anexo, Balancete, CalculoMissoesService, Compromisso, CompromissoEntrada, ConfirmacaoEntrada,
    DadosCompromisso, DadosEstorno, DadosLancamento, EstornoEntrada, Fechamento, FiltroLancamentos,
    Fundo, Lancamento, LancamentoEntrada, MAX_COMPROVANTE_BYTES, MesFechadoPolicy, OfertaPendente,
    UploadEntrada, extensao_do_comprovante, prefixo_comprovantes,
};
use crate::domain::shared::{AppError, Competencia, FieldError, RequestContext, fmt_utc};
use crate::infrastructure::sql::financeiro::{Confirmacao, Estorno, SqlFinanceiroRepository};

/// Validade das URLs assinadas (PRD §6.2).
const TTL_URL_SEGUNDOS: u32 = 300;
/// Teto de remoções por execução do Cron (limite de subrequests do plano Free).
const MAX_ORFAOS_POR_ROTINA: usize = 40;

fn repositorio(state: &AppState) -> SqlFinanceiroRepository<'_> {
    SqlFinanceiroRepository {
        db: state.db.as_ref(),
    }
}

fn agora(state: &AppState) -> String {
    fmt_utc(state.clock.now_utc())
}

/// Leituras do módulo.
pub struct ConsultarFinanceiroUseCase<'a> {
    pub state: &'a AppState,
}

impl ConsultarFinanceiroUseCase<'_> {
    pub async fn fundos(&self, ctx: &RequestContext) -> Result<Vec<Fundo>, AppError> {
        repositorio(self.state).fundos(ctx.church_id).await
    }

    /// Sem competência, o mês atual.
    pub async fn lancamentos(
        &self,
        ctx: &RequestContext,
        mut filtro: FiltroLancamentos,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<Lancamento>, i64), AppError> {
        filtro.competencia = self.competencia(Some(&filtro.competencia))?;
        repositorio(self.state)
            .lancamentos(ctx.church_id, &filtro, limite, offset)
            .await
    }

    fn competencia(&self, informada: Option<&str>) -> Result<String, AppError> {
        let competencia = match informada.filter(|v| !v.is_empty()) {
            Some(valor) => Competencia::parse(valor)?,
            None => Competencia::atual(self.state.clock.now_utc()),
        };
        Ok(competencia.as_str().to_string())
    }

    pub async fn balancete(
        &self,
        ctx: &RequestContext,
        competencia: Option<&str>,
    ) -> Result<Balancete, AppError> {
        let competencia = self.competencia(competencia)?;
        let dados = repositorio(self.state)
            .balancete(ctx.church_id, &competencia)
            .await?;
        // Mês fechado mantém os compromissos da data do fechamento (design D24).
        let compromissos = dados
            .fechamento
            .as_ref()
            .map_or(dados.compromissos_ativos, |f| {
                f.repasse_missoes_total_centavos
            });
        let soma = |campo: fn(&crate::domain::financeiro::SaldoFundo) -> i64| -> i64 {
            dados.fundos.iter().map(campo).sum()
        };
        let liquido = |tipo: &str| -> i64 {
            dados
                .categorias
                .iter()
                .filter(|c| c.tipo == tipo)
                .map(|c| c.valor_centavos)
                .sum()
        };
        Ok(Balancete {
            competencia,
            entradas_centavos: liquido("ENTRADA"),
            saidas_centavos: liquido("SAIDA"),
            saldo_anterior_centavos: soma(|f| f.saldo_anterior_centavos),
            saldo_final_centavos: soma(|f| f.saldo_final_centavos),
            missoes: CalculoMissoesService::calcular(compromissos, dados.arrecadado_missoes),
            fundos: dados.fundos,
            categorias: dados.categorias,
            fechamento: dados.fechamento,
        })
    }

    pub async fn compromissos(&self, ctx: &RequestContext) -> Result<Vec<Compromisso>, AppError> {
        repositorio(self.state).compromissos(ctx.church_id).await
    }

    pub async fn ofertas_pendentes(
        &self,
        ctx: &RequestContext,
    ) -> Result<Vec<OfertaPendente>, AppError> {
        repositorio(self.state)
            .ofertas_pendentes(ctx.church_id)
            .await
    }

    pub async fn fechamentos(&self, ctx: &RequestContext) -> Result<Vec<Fechamento>, AppError> {
        repositorio(self.state).fechamentos(ctx.church_id).await
    }
}

fn comprovante_invalido() -> AppError {
    AppError::validacao(vec![FieldError::new(
        "comprovante",
        "ERR_COMPROVANTE_INVALIDO",
    )])
}

pub struct CriarLancamentoUseCase<'a> {
    pub state: &'a AppState,
}

impl CriarLancamentoUseCase<'_> {
    /// O arquivo precisa ser da igreja, existir e ter o hash informado.
    async fn conferir(&self, ctx: &RequestContext, anexo: &Anexo) -> Result<(), AppError> {
        if !anexo.key.starts_with(&prefixo_comprovantes(ctx.church_id)) {
            return Err(comprovante_invalido());
        }
        let storage = &self.state.storage;
        let valido = storage.head(&anexo.key).await?.is_some_and(|meta| {
            meta.size <= MAX_COMPROVANTE_BYTES
                && extensao_do_comprovante(&meta.content_type).is_some()
        });
        if !valido || storage.sha256(&anexo.key).await?.as_ref() != Some(&anexo.sha256) {
            return Err(comprovante_invalido());
        }
        Ok(())
    }

    pub async fn executar(
        &self,
        ctx: &RequestContext,
        entrada: &LancamentoEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosLancamento::validar(entrada, self.state.clock.now_utc())?;
        if let Some(anexo) = &dados.anexo {
            self.conferir(ctx, anexo).await?;
        }
        let id = self.state.ids.uuid_v7();
        let gravado = repositorio(self.state)
            .lancar(ctx.church_id, id, &dados, ctx.user_id, &agora(self.state))
            .await?;
        gravado.then_some(id).ok_or_else(|| {
            AppError::validacao(vec![FieldError::new("fundo_id", "ERR_FUNDO_INVALIDO")])
        })
    }
}

pub struct EstornarLancamentoUseCase<'a> {
    pub state: &'a AppState,
}

impl EstornarLancamentoUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        original: Uuid,
        entrada: &EstornoEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosEstorno::validar(entrada, self.state.clock.now_utc())?;
        let id = self.state.ids.uuid_v7();
        let estorno = repositorio(self.state)
            .estornar(
                ctx.church_id,
                original,
                id,
                &dados,
                ctx.user_id,
                &agora(self.state),
            )
            .await?;
        match estorno {
            Estorno::Gravado => Ok(id),
            Estorno::Inexistente => Err(AppError::nao_encontrado()),
            Estorno::DeEstorno => Err(AppError::regra("ERR_ESTORNO_DE_ESTORNO")),
            Estorno::JaEstornado => Err(AppError::conflito("ERR_LANCAMENTO_JA_ESTORNADO")),
            Estorno::CompetenciaAnterior => Err(AppError::regra("ERR_COMPETENCIA_INVALIDA")),
        }
    }
}

pub struct GerarUrlUploadComprovanteUseCase<'a> {
    pub state: &'a AppState,
}

impl GerarUrlUploadComprovanteUseCase<'_> {
    /// Devolve a chave gerada pelo servidor e a URL de envio.
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        entrada: &UploadEntrada,
    ) -> Result<(String, PresignedUrl), AppError> {
        let extensao = entrada.validar()?;
        let key = format!(
            "{}{}.{extensao}",
            prefixo_comprovantes(ctx.church_id),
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

/// URL de download do comprovante de um lançamento.
pub struct BaixarComprovanteUseCase<'a> {
    pub state: &'a AppState,
}

impl BaixarComprovanteUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        lancamento: Uuid,
    ) -> Result<PresignedUrl, AppError> {
        let key = repositorio(self.state)
            .comprovante(ctx.church_id, lancamento)
            .await?
            .flatten()
            .ok_or_else(AppError::nao_encontrado)?;
        Ok(self
            .state
            .storage
            .presign_get(&key, TTL_URL_SEGUNDOS)
            .await?)
    }
}

pub struct ManterCompromissoUseCase<'a> {
    pub state: &'a AppState,
}

impl ManterCompromissoUseCase<'_> {
    pub async fn criar(
        &self,
        ctx: &RequestContext,
        entrada: &CompromissoEntrada,
    ) -> Result<Uuid, AppError> {
        let dados = DadosCompromisso::validar(entrada)?;
        let id = self.state.ids.uuid_v7();
        repositorio(self.state)
            .criar_compromisso(ctx.church_id, id, &dados, &agora(self.state))
            .await?;
        Ok(id)
    }

    pub async fn atualizar(
        &self,
        ctx: &RequestContext,
        id: Uuid,
        entrada: &CompromissoEntrada,
    ) -> Result<(), AppError> {
        let dados = DadosCompromisso::validar(entrada)?;
        let salvo = repositorio(self.state)
            .atualizar_compromisso(ctx.church_id, id, &dados)
            .await?;
        salvo.then_some(()).ok_or_else(AppError::nao_encontrado)
    }
}

pub struct ConfirmarOfertaEbdUseCase<'a> {
    pub state: &'a AppState,
}

impl ConfirmarOfertaEbdUseCase<'_> {
    /// Entra no caixa na competência do dia da confirmação (design D18).
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        oferta: Uuid,
        entrada: &ConfirmacaoEntrada,
    ) -> Result<Uuid, AppError> {
        let competencia = Competencia::atual(self.state.clock.now_utc());
        let id = self.state.ids.uuid_v7();
        let confirmacao = repositorio(self.state)
            .confirmar_oferta(
                ctx.church_id,
                oferta,
                id,
                competencia.as_str(),
                entrada.valor_centavos,
                ctx.user_id,
                &agora(self.state),
            )
            .await?;
        match confirmacao {
            Confirmacao::Gravada => Ok(id),
            Confirmacao::Inexistente => Err(AppError::nao_encontrado()),
            Confirmacao::JaConfirmada => Err(AppError::conflito("ERR_OFERTA_JA_CONFIRMADA")),
            Confirmacao::ValorAlterado => Err(AppError::conflito("ERR_OFERTA_ALTERADA")),
        }
    }
}

pub struct FecharMesUseCase<'a> {
    pub state: &'a AppState,
}

impl FecharMesUseCase<'_> {
    /// Fecha o mês atual ou um passado, uma única vez (design D23).
    pub async fn executar(&self, ctx: &RequestContext, competencia: &str) -> Result<(), AppError> {
        if competencia.is_empty() {
            return Err(AppError::validacao(vec![FieldError::new(
                "competencia",
                "ERR_COMPETENCIA_INVALIDA",
            )]));
        }
        let competencia =
            MesFechadoPolicy::competencia(Some(competencia), self.state.clock.now_utc())?;
        let fechada = repositorio(self.state)
            .fechar(
                ctx.church_id,
                competencia.as_str(),
                ctx.user_id,
                &agora(self.state),
            )
            .await?;
        fechada
            .then_some(())
            .ok_or_else(|| AppError::conflito("ERR_COMPETENCIA_JA_FECHADA"))
    }
}

/// Remove comprovantes enviados há mais de 24 horas sem lançamento (task 5.4).
pub async fn rotina_diaria(state: &AppState) -> Result<u64, AppError> {
    let church_id = state.config.church_id;
    let limite = state.clock.now_utc() - Duration::hours(24);
    let antigos: Vec<String> = state
        .storage
        .list(&prefixo_comprovantes(church_id))
        .await?
        .into_iter()
        .filter(|meta| meta.uploaded_at < limite)
        .map(|meta| meta.key)
        .collect();
    if antigos.is_empty() {
        return Ok(0);
    }
    let usados = repositorio(state).comprovantes_usados(church_id).await?;
    let mut removidos = 0;
    for key in antigos
        .iter()
        .filter(|key| !usados.contains(key))
        .take(MAX_ORFAOS_POR_ROTINA)
    {
        state.storage.delete(key).await?;
        removidos += 1;
    }
    Ok(removidos)
}

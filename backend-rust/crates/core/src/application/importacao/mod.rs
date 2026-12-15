//! Caso de uso da importação de legado (spec `importacao`).

use uuid::Uuid;

use super::AppState;
use crate::application::ports::DbError;
use crate::domain::importacao::{
    Lote, LoteEntrada, ResultadoLote, SaldoImportado, TipoImportacao, erro_na_linha,
    validar_membros, validar_saldos,
};
use crate::domain::rbac::{Escopo, PermissaoPolicy};
use crate::domain::shared::{AppError, FieldError, RequestContext, fmt_utc};
use crate::infrastructure::sql::financeiro::SqlFinanceiroRepository;
use crate::infrastructure::sql::importacao::{Gravacao, LoteGravado, SqlImportacaoRepository};

pub struct ImportarLoteLegadoUseCase<'a> {
    pub state: &'a AppState,
}

/// Reenvio: mesmo conteúdo devolve o resultado original; outro conteúdo é recusado.
fn repetido(gravado: LoteGravado, lote: &Lote) -> Result<ResultadoLote, AppError> {
    if gravado.request_hash != lote.hash {
        return Err(AppError::regra("ERR_LOTE_DIVERGENTE"));
    }
    Ok(gravado.resultado)
}

impl ImportarLoteLegadoUseCase<'_> {
    fn repositorio(&self) -> SqlImportacaoRepository<'_> {
        SqlImportacaoRepository {
            db: self.state.db.as_ref(),
        }
    }

    pub async fn executar(
        &self,
        ctx: &RequestContext,
        entrada: &LoteEntrada,
    ) -> Result<ResultadoLote, AppError> {
        let tipo = TipoImportacao::parse(&entrada.tipo).ok_or_else(|| {
            AppError::validacao(vec![FieldError::new("tipo", "ERR_TIPO_INVALIDO")])
        })?;
        if PermissaoPolicy::escopo(ctx.perfil, tipo.acao()) == Escopo::Negado {
            return Err(AppError::acesso_negado());
        }
        let lote = Lote::validar(entrada, tipo)?;
        if let Some(gravado) = self.repositorio().lote(ctx.church_id, &lote).await? {
            return repetido(gravado, &lote);
        }
        let agora = fmt_utc(self.state.clock.now_utc());
        let gravacao = Gravacao {
            church_id: ctx.church_id,
            user_id: ctx.user_id,
            agora: &agora,
            lote: &lote,
        };
        match tipo {
            TipoImportacao::Membros => self.membros(gravacao, entrada).await,
            TipoImportacao::Saldos => self.saldos(gravacao, entrada).await,
        }
    }

    fn com_ids<T>(&self, itens: Vec<T>) -> Vec<(Uuid, T)> {
        itens
            .into_iter()
            .map(|item| (self.state.ids.uuid_v7(), item))
            .collect()
    }

    /// Dois envios simultâneos do mesmo lote: o segundo falha na chave e lê o resultado.
    async fn concorrente(&self, g: Gravacao<'_>, erro: DbError) -> Result<ResultadoLote, AppError> {
        match self.repositorio().lote(g.church_id, g.lote).await? {
            Some(gravado) => repetido(gravado, g.lote),
            None => Err(erro.into()),
        }
    }

    async fn membros(
        &self,
        g: Gravacao<'_>,
        entrada: &LoteEntrada,
    ) -> Result<ResultadoLote, AppError> {
        let membros = validar_membros(&entrada.registros, self.state.clock.now_utc())?;
        let membros = self.com_ids(membros);
        match self.repositorio().gravar_membros(g, &membros).await {
            Ok(resultado) => Ok(resultado),
            Err(erro @ DbError::Unique(_)) => self.concorrente(g, erro).await,
            Err(erro) => Err(erro.into()),
        }
    }

    async fn saldos(
        &self,
        g: Gravacao<'_>,
        entrada: &LoteEntrada,
    ) -> Result<ResultadoLote, AppError> {
        let financeiro = SqlFinanceiroRepository {
            db: self.state.db.as_ref(),
        };
        let fundos = financeiro.fundos(g.church_id).await?;
        let saldos = validar_saldos(&entrada.registros, &fundos, self.state.clock.now_utc())?;
        // Aponta a linha do mês fechado; o trigger continua sendo a garantia.
        let fechados = financeiro.fechamentos(g.church_id).await?;
        let fechado = |s: &&SaldoImportado| {
            fechados
                .iter()
                .any(|f| f.competencia == s.competencia.as_str())
        };
        if let Some(saldo) = saldos.iter().find(fechado) {
            return Err(erro_na_linha(409, "ERR_COMPETENCIA_FECHADA", saldo.linha));
        }
        let saldos = self.com_ids(saldos);
        match self.repositorio().gravar_saldos(g, &saldos).await {
            Ok(resultado) => Ok(resultado),
            Err(erro @ DbError::Unique(_)) => self.concorrente(g, erro).await,
            Err(erro @ DbError::Check(_)) => {
                let itens: Vec<SaldoImportado> = saldos.into_iter().map(|(_, s)| s).collect();
                match self
                    .repositorio()
                    .linha_com_saldo(g.church_id, &itens)
                    .await?
                {
                    Some(linha) => Err(erro_na_linha(409, "ERR_SALDO_JA_INFORMADO", linha)),
                    None => self.concorrente(g, erro).await,
                }
            }
            Err(erro) => Err(erro.into()),
        }
    }
}

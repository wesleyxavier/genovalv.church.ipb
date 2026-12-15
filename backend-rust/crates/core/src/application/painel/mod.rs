//! Painel do membro, painel administrativo e aniversariantes (spec `painel`).

use chrono::{Datelike, Duration, NaiveDate};

use super::AppState;
use crate::domain::administracao::comemoracao;
use crate::domain::eventos::limites_do_mes;
use crate::domain::shared::{
    AppError, Competencia, FieldError, RequestContext, data_hora_sao_paulo, fmt_utc, hoje_sao_paulo,
};
use crate::infrastructure::sql::comunicados::{self, Comunicado, Visao};
use crate::infrastructure::sql::painel::{self as sql, Contadores, Janela, ProximoEvento};

/// Itens de cada lista do painel do membro.
const LIMITE: i64 = 3;
/// Dias em que um publicado conta como novo, como na lista de comunicados.
const DIAS_NOVO: i64 = 7;

fn inicio_da_semana(state: &AppState) -> String {
    hoje_sao_paulo(state.clock.now_utc() - Duration::days(DIAS_NOVO))
}

#[derive(Debug)]
pub struct PainelMembro {
    pub eventos: Vec<ProximoEvento>,
    pub inscricoes: i64,
    pub comunicados: Vec<Comunicado>,
    /// Publicados depois desta data aparecem como novos.
    pub novos_desde: String,
}

pub async fn do_membro(state: &AppState, ctx: &RequestContext) -> Result<PainelMembro, AppError> {
    let now = state.clock.now_utc();
    let (eventos, inscricoes) = sql::proximos_eventos(
        state.db.as_ref(),
        ctx.church_id,
        ctx.user_id,
        &data_hora_sao_paulo(now),
        LIMITE,
    )
    .await?;
    let hoje = hoje_sao_paulo(now);
    // Mesmo para quem gerencia, o painel mostra somente o publicado e vigente.
    let visao = Visao {
        church_id: ctx.church_id,
        gestao: false,
        hoje: &hoje,
    };
    let (comunicados, _) = comunicados::listar(state.db.as_ref(), visao, LIMITE, 0).await?;
    Ok(PainelMembro {
        eventos,
        inscricoes,
        comunicados,
        novos_desde: inicio_da_semana(state),
    })
}

pub async fn administrativo(
    state: &AppState,
    ctx: &RequestContext,
) -> Result<Contadores, AppError> {
    let now = state.clock.now_utc();
    let (mes_desde, mes_ate) =
        limites_do_mes(Competencia::atual(now).as_str()).ok_or_else(AppError::interno)?;
    let janela = Janela {
        church_id: ctx.church_id,
        hoje: &hoje_sao_paulo(now),
        agora: &data_hora_sao_paulo(now),
        agora_utc: &fmt_utc(now),
        mes_desde: &mes_desde,
        mes_ate: &mes_ate,
        semana: &inicio_da_semana(state),
    };
    sql::contadores(state.db.as_ref(), janela).await
}

#[derive(Debug, serde::Serialize)]
pub struct Aniversariante {
    pub id: String,
    pub nome: String,
    /// Data da comemoração no ano corrente.
    pub data: String,
    pub idade: i32,
}

/// `mes` de 1 a 12; sem ele, o mês atual.
pub async fn aniversariantes(
    state: &AppState,
    ctx: &RequestContext,
    mes: Option<&str>,
) -> Result<(u32, Vec<Aniversariante>), AppError> {
    let hoje = hoje_sao_paulo(state.clock.now_utc());
    let atual = NaiveDate::parse_from_str(&hoje, "%Y-%m-%d")
        .ok()
        .ok_or_else(AppError::interno)?;
    let mes = match mes {
        None => atual.month(),
        Some(v) => v
            .parse()
            .ok()
            .filter(|m| (1..=12).contains(m))
            .ok_or_else(|| {
                AppError::validacao(vec![FieldError::new("mes", "ERR_VALOR_INVALIDO")])
            })?,
    };
    let linhas =
        sql::aniversariantes(state.db.as_ref(), ctx.church_id, &format!("{mes:02}")).await?;
    let items = linhas
        .into_iter()
        .filter_map(|(id, nome, nascimento)| {
            let (data, idade) = comemoracao(&nascimento, atual.year())?;
            Some(Aniversariante {
                id,
                nome,
                data,
                idade,
            })
        })
        .collect();
    Ok((mes, items))
}

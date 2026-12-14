use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::application::financeiro::{
    BaixarComprovanteUseCase, ConfirmarOfertaEbdUseCase, ConsultarFinanceiroUseCase,
    CriarLancamentoUseCase, EstornarLancamentoUseCase, FecharMesUseCase,
    GerarUrlUploadComprovanteUseCase, ManterCompromissoUseCase,
};
use crate::application::ports::PresignedUrl;
use crate::domain::financeiro::{
    CompromissoEntrada, ConfirmacaoEntrada, EstornoEntrada, FiltroLancamentos, LancamentoEntrada,
    UploadEntrada,
};
use crate::domain::rbac::Acao;
use crate::domain::shared::{AppError, fmt_utc};
use crate::presentation::http::{HttpRequest, HttpResponse};
use crate::presentation::router::{HandlerFuture, HandlerInput, Idem, Router};

pub fn register(r: &mut Router) {
    r.get(
        "/api/financeiro/fundos",
        Acao::FinanceiroVerBalancete,
        fundos,
    );
    r.get(
        "/api/financeiro/balancete",
        Acao::FinanceiroVerBalancete,
        balancete,
    );
    r.get(
        "/api/financeiro/fechamentos",
        Acao::FinanceiroVerBalancete,
        fechamentos,
    );
    r.post(
        "/api/financeiro/fechamentos",
        Acao::FinanceiroFecharMes,
        fechar,
    )
    .audita("financeiro.fechamento", "fechamento");
    r.get(
        "/api/financeiro/lancamentos",
        Acao::FinanceiroVerLancamentos,
        lancamentos,
    );
    r.post(
        "/api/financeiro/lancamentos",
        Acao::FinanceiroLancar,
        lancar,
    )
    .idempotency(Idem::Required)
    .audita("financeiro.lancamento", "lancamento");
    r.post(
        "/api/financeiro/lancamentos/{id}/estorno",
        Acao::FinanceiroLancar,
        estornar,
    )
    .idempotency(Idem::Required)
    .audita("financeiro.estorno", "lancamento");
    r.get(
        "/api/financeiro/lancamentos/{id}/comprovante",
        Acao::FinanceiroVerLancamentos,
        comprovante,
    );
    r.post(
        "/api/financeiro/comprovantes/url-upload",
        Acao::FinanceiroLancar,
        url_upload,
    );
    r.get(
        "/api/financeiro/compromissos",
        Acao::FinanceiroVerLancamentos,
        compromissos,
    );
    r.post(
        "/api/financeiro/compromissos",
        Acao::FinanceiroLancar,
        criar_compromisso,
    )
    .audita("financeiro.compromisso_criar", "compromisso");
    r.put(
        "/api/financeiro/compromissos/{id}",
        Acao::FinanceiroLancar,
        atualizar_compromisso,
    )
    .audita("financeiro.compromisso_editar", "compromisso");
    r.get(
        "/api/financeiro/ofertas-ebd",
        Acao::FinanceiroConfirmarOferta,
        ofertas,
    );
    r.post(
        "/api/financeiro/ofertas-ebd/{id}/confirmacao",
        Acao::FinanceiroConfirmarOferta,
        confirmar,
    )
    .audita("financeiro.oferta_confirmar", "oferta");
}

#[derive(Default, Deserialize)]
struct FechamentoEntrada {
    #[serde(default)]
    competencia: String,
}

/// Identificador malformado não existe.
fn id_do_caminho(req: &HttpRequest) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param("id")?).map_err(|_| AppError::nao_encontrado())
}

fn consulta<'a>(i: &HandlerInput<'a>) -> ConsultarFinanceiroUseCase<'a> {
    ConsultarFinanceiroUseCase { state: i.state }
}

fn url_assinada(url: &PresignedUrl) -> serde_json::Value {
    json!({ "url": url.url, "expira_em": fmt_utc(url.expires_at) })
}

fn fundos(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let fundos = consulta(&i).fundos(i.ctx).await?;
        Ok(HttpResponse::json(200, &json!({ "items": fundos })))
    })
}

fn balancete(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let competencia = i.req.query.get("competencia").map(String::as_str);
        let balancete = consulta(&i).balancete(i.ctx, competencia).await?;
        Ok(HttpResponse::json(200, &balancete))
    })
}

fn fechamentos(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let fechamentos = consulta(&i).fechamentos(i.ctx).await?;
        Ok(HttpResponse::json(200, &json!({ "items": fechamentos })))
    })
}

fn fechar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: FechamentoEntrada = i.req.parse_json()?;
        FecharMesUseCase { state: i.state }
            .executar(i.ctx, &entrada.competencia)
            .await?;
        Ok(HttpResponse::json(
            201,
            &json!({ "competencia": entrada.competencia }),
        ))
    })
}

fn lancamentos(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let paginacao = i.req.paginacao()?;
        let opcional = |nome: &str| i.req.query.get(nome).filter(|v| !v.is_empty()).cloned();
        let filtro = FiltroLancamentos {
            competencia: opcional("competencia").unwrap_or_default(),
            fundo_id: opcional("fundo_id"),
            tipo: opcional("tipo"),
        };
        let (itens, total) = consulta(&i)
            .lancamentos(
                i.ctx,
                filtro,
                i64::from(paginacao.page_size),
                paginacao.offset(),
            )
            .await?;
        Ok(paginacao.envelope(&itens, total))
    })
}

fn lancar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: LancamentoEntrada = i.req.parse_json()?;
        let id = CriarLancamentoUseCase { state: i.state }
            .executar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn estornar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let original = id_do_caminho(i.req)?;
        let entrada: EstornoEntrada = i.req.parse_json()?;
        let id = EstornarLancamentoUseCase { state: i.state }
            .executar(i.ctx, original, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn comprovante(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req)?;
        let url = BaixarComprovanteUseCase { state: i.state }
            .executar(i.ctx, id)
            .await?;
        Ok(HttpResponse::json(200, &url_assinada(&url)))
    })
}

fn url_upload(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: UploadEntrada = i.req.parse_json()?;
        let (key, url) = GerarUrlUploadComprovanteUseCase { state: i.state }
            .executar(i.ctx, &entrada)
            .await?;
        let mut corpo = url_assinada(&url);
        corpo["key"] = json!(key);
        Ok(HttpResponse::json(200, &corpo))
    })
}

fn compromissos(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let itens = consulta(&i).compromissos(i.ctx).await?;
        Ok(HttpResponse::json(200, &json!({ "items": itens })))
    })
}

fn criar_compromisso(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: CompromissoEntrada = i.req.parse_json()?;
        let id = ManterCompromissoUseCase { state: i.state }
            .criar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn atualizar_compromisso(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req)?;
        let entrada: CompromissoEntrada = i.req.parse_json()?;
        ManterCompromissoUseCase { state: i.state }
            .atualizar(i.ctx, id, &entrada)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn ofertas(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let itens = consulta(&i).ofertas_pendentes(i.ctx).await?;
        Ok(HttpResponse::json(200, &json!({ "items": itens })))
    })
}

fn confirmar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let oferta = id_do_caminho(i.req)?;
        let entrada: ConfirmacaoEntrada = i.req.parse_json()?;
        let id = ConfirmarOfertaEbdUseCase { state: i.state }
            .executar(i.ctx, oferta, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

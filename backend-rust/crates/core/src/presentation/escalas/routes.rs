use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::application::escalas::{
    CultosUseCase, EscalasUseCase, PacoteOfflineUseCase, VinculosUseCase,
};
use crate::domain::escalas::{AlteracaoEntrada, CultoEntrada, ItemEntrada, Papel};
use crate::domain::rbac::Acao;
use crate::domain::shared::{AppError, FieldError};
use crate::presentation::http::{HttpRequest, HttpResponse, decodificar_segmento};
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/cultos", Acao::EscalaConsultar, listar);
    r.post("/api/cultos", Acao::CultoGerenciar, criar)
        .audita("escala.culto_criar", "culto");
    r.put("/api/cultos/{id}", Acao::CultoGerenciar, atualizar)
        .audita("escala.culto_editar", "culto");
    r.delete("/api/cultos/{id}", Acao::CultoGerenciar, excluir)
        .audita("escala.culto_excluir", "culto");
    r.get("/api/cultos/{id}/escalas", Acao::EscalaConsultar, obter);
    r.post("/api/cultos/{id}/escalas", Acao::EscalaGerenciar, escalar)
        .audita("escala.escalar", "culto");
    r.get(
        "/api/cultos/{id}/candidatos",
        Acao::EscalaGerenciar,
        candidatos,
    );
    r.put("/api/escalas/{id}", Acao::EscalaGerenciar, alterar)
        .audita("escala.alterar", "escala");
    r.delete("/api/escalas/{id}", Acao::EscalaGerenciar, remover)
        .audita("escala.remover", "escala");
    r.post(
        "/api/escalas/{id}/substituicao",
        Acao::EscalaGerenciar,
        substituir,
    )
    .audita("escala.substituir", "escala");
    r.get("/api/escalas/offline-pacote", Acao::EscalaConsultar, pacote);
    r.get("/api/ministerios", Acao::EscalaGerenciar, ministerios);
    r.put(
        "/api/ministerios/{nome}/{papel}/{membro_id}",
        Acao::VinculoGerenciar,
        vincular,
    )
    .audita("escala.vinculo_incluir", "membro");
    r.delete(
        "/api/ministerios/{nome}/{papel}/{membro_id}",
        Acao::VinculoGerenciar,
        desvincular,
    )
    .audita("escala.vinculo_remover", "membro");
}

/// Identificador malformado não existe.
fn id_do_caminho(req: &HttpRequest, nome: &str) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param(nome)?).map_err(|_| AppError::nao_encontrado())
}

fn escalas<'a>(i: &HandlerInput<'a>) -> EscalasUseCase<'a> {
    EscalasUseCase {
        state: i.state,
        escopo: i.escopo,
    }
}

/// `?periodo=proximos|anteriores`.
fn listar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let anteriores = match i.req.query.get("periodo").map(String::as_str) {
            None | Some("proximos") => false,
            Some("anteriores") => true,
            Some(_) => {
                let campo = FieldError::new("periodo", "ERR_VALOR_INVALIDO");
                return Err(AppError::validacao(vec![campo]));
            }
        };
        let paginacao = i.req.paginacao()?;
        let (itens, total) = CultosUseCase { state: i.state }
            .listar(
                i.ctx,
                anteriores,
                i64::from(paginacao.page_size),
                paginacao.offset(),
            )
            .await?;
        Ok(paginacao.envelope(&itens, total))
    })
}

fn obter(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let culto = CultosUseCase { state: i.state }.obter(i.ctx, id).await?;
        Ok(HttpResponse::json(200, &culto))
    })
}

fn criar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: CultoEntrada = i.req.parse_json()?;
        let id = CultosUseCase { state: i.state }
            .criar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn atualizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let entrada: CultoEntrada = i.req.parse_json()?;
        CultosUseCase { state: i.state }
            .atualizar(i.ctx, id, &entrada)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn excluir(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        CultosUseCase { state: i.state }.excluir(i.ctx, id).await?;
        Ok(HttpResponse::no_content())
    })
}

fn escalar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let culto = id_do_caminho(i.req, "id")?;
        let entrada: ItemEntrada = i.req.parse_json()?;
        let id = escalas(&i).escalar(i.ctx, culto, &entrada).await?;
        Ok(HttpResponse::created(id))
    })
}

fn candidatos(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let culto = id_do_caminho(i.req, "id")?;
        let ministerio = i.req.query.get("ministerio").map_or("", String::as_str);
        let itens = escalas(&i).candidatos(i.ctx, culto, ministerio).await?;
        Ok(HttpResponse::json(200, &json!({ "items": itens })))
    })
}

fn alterar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let entrada: AlteracaoEntrada = i.req.parse_json()?;
        escalas(&i).alterar(i.ctx, id, &entrada).await?;
        Ok(HttpResponse::no_content())
    })
}

#[derive(Deserialize)]
struct Substituicao {
    #[serde(default)]
    membro_id: String,
}

fn substituir(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let corpo: Substituicao = i.req.parse_json()?;
        escalas(&i).substituir(i.ctx, id, &corpo.membro_id).await?;
        Ok(HttpResponse::no_content())
    })
}

fn remover(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        escalas(&i).remover(i.ctx, id).await?;
        Ok(HttpResponse::no_content())
    })
}

fn pacote(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let pacote = PacoteOfflineUseCase { state: i.state }
            .executar(i.ctx)
            .await?;
        Ok(HttpResponse::json(200, &pacote))
    })
}

fn ministerios(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let itens = escalas(&i).ministerios(i.ctx).await?;
        Ok(HttpResponse::json(200, &json!({ "items": itens })))
    })
}

/// `/api/ministerios/{nome}/{lideres|membros}/{membro_id}`.
fn vinculo_do_caminho(req: &HttpRequest) -> Result<(String, Papel, Uuid), AppError> {
    let papel = Papel::parse(req.param("papel")?).ok_or_else(AppError::nao_encontrado)?;
    let nome = decodificar_segmento(req.param("nome")?).ok_or_else(AppError::nao_encontrado)?;
    Ok((nome, papel, id_do_caminho(req, "membro_id")?))
}

fn vincular(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let (nome, papel, membro) = vinculo_do_caminho(i.req)?;
        VinculosUseCase { state: i.state }
            .vincular(i.ctx, &nome, papel, membro)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn desvincular(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let (nome, papel, membro) = vinculo_do_caminho(i.req)?;
        VinculosUseCase { state: i.state }
            .desvincular(i.ctx, &nome, papel, membro)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

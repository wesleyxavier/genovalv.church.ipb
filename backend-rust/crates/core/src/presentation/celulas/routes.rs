use serde_json::json;
use uuid::Uuid;

use crate::application::celulas::{
    ConsultarCelulasUseCase, GerenciarCelulasUseCase, ReuniaoUseCase,
};
use crate::domain::celulas::{CelulaEntrada, ReuniaoEntrada};
use crate::domain::rbac::Acao;
use crate::domain::shared::AppError;
use crate::presentation::http::{HttpRequest, HttpResponse};
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/celulas", Acao::CelulaConsultar, listar);
    r.post("/api/celulas", Acao::CelulaGerenciar, criar)
        .audita("celula.criar", "celula");
    r.get("/api/celulas/{id}", Acao::CelulaConsultar, detalhar);
    r.put("/api/celulas/{id}", Acao::CelulaGerenciar, atualizar)
        .audita("celula.editar", "celula");
    r.put(
        "/api/celulas/{id}/membros/{membro_id}",
        Acao::CelulaGerenciar,
        adicionar,
    )
    .audita("celula.participante_incluir", "celula");
    r.delete(
        "/api/celulas/{id}/membros/{membro_id}",
        Acao::CelulaGerenciar,
        remover,
    )
    .audita("celula.participante_remover", "celula");
    r.get(
        "/api/celulas/{id}/reunioes",
        Acao::CelulaConsultar,
        reunioes,
    );
    r.post(
        "/api/celulas/{id}/reunioes",
        Acao::CelulaRegistrarReuniao,
        registrar,
    )
    .audita("celula.reuniao", "celula");
    r.put(
        "/api/celulas/{id}/reunioes/{reuniao_id}",
        Acao::CelulaRegistrarReuniao,
        corrigir,
    )
    .audita("celula.reuniao_corrigir", "celula");
}

/// Identificador malformado não existe.
fn id_do_caminho(req: &HttpRequest, nome: &str) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param(nome)?).map_err(|_| AppError::nao_encontrado())
}

fn consulta<'a>(i: &HandlerInput<'a>) -> ConsultarCelulasUseCase<'a> {
    ConsultarCelulasUseCase {
        state: i.state,
        escopo: i.escopo,
    }
}

fn reuniao<'a>(i: &HandlerInput<'a>) -> ReuniaoUseCase<'a> {
    ReuniaoUseCase {
        state: i.state,
        escopo: i.escopo,
    }
}

fn listar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let celulas = consulta(&i).listar(i.ctx).await?;
        Ok(HttpResponse::json(200, &json!({ "items": celulas })))
    })
}

fn detalhar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let celula = consulta(&i).detalhar(i.ctx, id).await?;
        Ok(HttpResponse::json(200, &celula))
    })
}

fn criar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: CelulaEntrada = i.req.parse_json()?;
        let id = GerenciarCelulasUseCase { state: i.state }
            .criar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn atualizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let entrada: CelulaEntrada = i.req.parse_json()?;
        GerenciarCelulasUseCase { state: i.state }
            .atualizar(i.ctx, id, &entrada)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn adicionar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let celula = id_do_caminho(i.req, "id")?;
        let membro = id_do_caminho(i.req, "membro_id")?;
        GerenciarCelulasUseCase { state: i.state }
            .adicionar(i.ctx, celula, membro)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn remover(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let celula = id_do_caminho(i.req, "id")?;
        let membro = id_do_caminho(i.req, "membro_id")?;
        GerenciarCelulasUseCase { state: i.state }
            .remover(i.ctx, celula, membro)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn reunioes(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let paginacao = i.req.paginacao()?;
        let (itens, total) = consulta(&i)
            .reunioes(
                i.ctx,
                id,
                i64::from(paginacao.page_size),
                paginacao.offset(),
            )
            .await?;
        Ok(paginacao.envelope(&itens, total))
    })
}

fn registrar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let celula = id_do_caminho(i.req, "id")?;
        let entrada: ReuniaoEntrada = i.req.parse_json()?;
        let id = reuniao(&i).registrar(i.ctx, celula, &entrada).await?;
        Ok(HttpResponse::created(id))
    })
}

fn corrigir(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let celula = id_do_caminho(i.req, "id")?;
        let id = id_do_caminho(i.req, "reuniao_id")?;
        let entrada: ReuniaoEntrada = i.req.parse_json()?;
        reuniao(&i).corrigir(i.ctx, celula, id, &entrada).await?;
        Ok(HttpResponse::no_content())
    })
}

//! `/api/eventos` e `/api/inscricoes` (spec `eventos`).

use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::application::eventos::{
    ConsultarEventosUseCase, InscricaoUseCase, ManterEventoUseCase, agora, gerencia,
};
use crate::domain::eventos::EventoEntrada;
use crate::domain::rbac::Acao;
use crate::domain::shared::AppError;
use crate::infrastructure::sql::eventos::Evento;
use crate::presentation::http::{HttpRequest, HttpResponse};
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/eventos", Acao::EventoConsultar, do_mes);
    r.get("/api/eventos/{id}", Acao::EventoConsultar, obter);
    r.post("/api/eventos", Acao::EventoGerenciar, criar);
    r.put("/api/eventos/{id}", Acao::EventoGerenciar, atualizar);
    r.post(
        "/api/eventos/{id}/publicacao",
        Acao::EventoGerenciar,
        publicar,
    );
    r.post(
        "/api/eventos/{id}/cancelamento",
        Acao::EventoGerenciar,
        cancelar,
    );
    r.put(
        "/api/eventos/{id}/inscricao",
        Acao::EventoInscrever,
        inscrever,
    );
    r.delete(
        "/api/eventos/{id}/inscricao",
        Acao::EventoInscrever,
        desinscrever,
    );
    r.get("/api/inscricoes", Acao::EventoInscrever, inscricoes);
}

#[derive(Debug, Serialize)]
struct EventoDto {
    id: String,
    titulo: String,
    descricao: Option<String>,
    inicio: String,
    fim: String,
    local: Option<String>,
    responsavel: Option<String>,
    estado: String,
    encerrado: bool,
    inscrito: bool,
    /// Somente para quem gerencia.
    #[serde(skip_serializing_if = "Option::is_none")]
    total_inscritos: Option<i64>,
}

fn dto(i: &HandlerInput<'_>, e: Evento) -> EventoDto {
    EventoDto {
        encerrado: e.fim < agora(i.state),
        total_inscritos: gerencia(i.ctx).then_some(e.total_inscritos),
        id: e.id,
        titulo: e.titulo,
        descricao: e.descricao,
        inicio: e.inicio,
        fim: e.fim,
        local: e.local,
        responsavel: e.responsavel,
        estado: e.estado,
        inscrito: e.inscrito,
    }
}

fn id_de(req: &HttpRequest) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param("id")?).map_err(|_| AppError::nao_encontrado())
}

fn do_mes(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let mes = i.req.query.get("mes").map(String::as_str);
        let (mes, eventos) = ConsultarEventosUseCase { state: i.state }
            .do_mes(i.ctx, mes)
            .await?;
        let items: Vec<EventoDto> = eventos.into_iter().map(|e| dto(&i, e)).collect();
        Ok(HttpResponse::json(
            200,
            &json!({ "mes": mes, "items": items }),
        ))
    })
}

fn obter(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let evento = ConsultarEventosUseCase { state: i.state }
            .obter(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::json(200, &dto(&i, evento)))
    })
}

fn inscricoes(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let pagina = i.req.paginacao()?;
        let (eventos, total) = ConsultarEventosUseCase { state: i.state }
            .minhas_inscricoes(i.ctx, i64::from(pagina.page_size), pagina.offset())
            .await?;
        let items: Vec<EventoDto> = eventos.into_iter().map(|e| dto(&i, e)).collect();
        Ok(pagina.envelope(&items, total))
    })
}

fn criar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: EventoEntrada = i.req.parse_json()?;
        let id = ManterEventoUseCase { state: i.state }
            .criar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn atualizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_de(i.req)?;
        let entrada: EventoEntrada = i.req.parse_json()?;
        ManterEventoUseCase { state: i.state }
            .atualizar(i.ctx, id, &entrada)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn publicar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ManterEventoUseCase { state: i.state }
            .publicar(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn cancelar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ManterEventoUseCase { state: i.state }
            .cancelar(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn inscrever(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        InscricaoUseCase { state: i.state }
            .inscrever(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn desinscrever(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        InscricaoUseCase { state: i.state }
            .cancelar(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

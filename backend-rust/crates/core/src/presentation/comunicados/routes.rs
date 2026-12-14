//! `/api/comunicados` (spec `comunicados`).

use chrono::Duration;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::application::comunicados::{
    ConsultarComunicadosUseCase, ManterComunicadoUseCase, gerencia, hoje,
};
use crate::domain::comunicados::{ComunicadoEntrada, ImagemEntrada, situacao};
use crate::domain::rbac::Acao;
use crate::domain::shared::{AppError, fmt_utc, hoje_sao_paulo};
use crate::infrastructure::sql::comunicados::Comunicado;
use crate::presentation::http::{HttpRequest, HttpResponse};
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

/// Dias em que um publicado aparece como "Novo".
const DIAS_NOVO: i64 = 7;

pub fn register(r: &mut Router) {
    r.get("/api/comunicados", Acao::ComunicadoConsultar, listar);
    r.get("/api/comunicados/{id}", Acao::ComunicadoConsultar, obter);
    r.post("/api/comunicados", Acao::ComunicadoGerenciar, criar);
    r.put(
        "/api/comunicados/{id}",
        Acao::ComunicadoGerenciar,
        atualizar,
    );
    r.post(
        "/api/comunicados/{id}/publicacao",
        Acao::ComunicadoGerenciar,
        publicar,
    );
    r.post(
        "/api/comunicados/{id}/retirada",
        Acao::ComunicadoGerenciar,
        retirar,
    );
    r.post(
        "/api/comunicados/imagens/url-upload",
        Acao::ComunicadoGerenciar,
        url_imagem,
    );
}

#[derive(Debug, Serialize)]
struct ComunicadoDto {
    id: String,
    titulo: String,
    conteudo: String,
    data_publicacao: Option<String>,
    validade: Option<String>,
    situacao: &'static str,
    novo: bool,
    /// Somente para quem gerencia, para manter a imagem na edição.
    #[serde(skip_serializing_if = "Option::is_none")]
    imagem_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    imagem_url: Option<String>,
}

fn dto(i: &HandlerInput<'_>, c: Comunicado, imagem_url: Option<String>) -> ComunicadoDto {
    let situacao = situacao(
        &c.estado,
        c.publica_em.as_deref(),
        c.expira_em.as_deref(),
        &hoje(i.state),
    );
    let inicio_novo = hoje_sao_paulo(i.state.clock.now_utc() - Duration::days(DIAS_NOVO));
    let novo = situacao == "PUBLICADO" && c.publica_em.as_ref().is_some_and(|d| *d > inicio_novo);
    ComunicadoDto {
        id: c.id,
        titulo: c.titulo,
        conteudo: c.conteudo,
        data_publicacao: c.publica_em,
        validade: c.expira_em,
        situacao,
        novo,
        imagem_key: c.imagem_key.filter(|_| gerencia(i.ctx)),
        imagem_url,
    }
}

fn id_de(req: &HttpRequest) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param("id")?).map_err(|_| AppError::nao_encontrado())
}

fn listar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let pagina = i.req.paginacao()?;
        let (comunicados, total) = ConsultarComunicadosUseCase { state: i.state }
            .listar(i.ctx, i64::from(pagina.page_size), pagina.offset())
            .await?;
        let items: Vec<ComunicadoDto> = comunicados.into_iter().map(|c| dto(&i, c, None)).collect();
        Ok(pagina.envelope(&items, total))
    })
}

fn obter(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let (comunicado, imagem) = ConsultarComunicadosUseCase { state: i.state }
            .obter(i.ctx, id_de(i.req)?)
            .await?;
        let url = imagem.map(|p| p.url);
        Ok(HttpResponse::json(200, &dto(&i, comunicado, url)))
    })
}

fn criar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: ComunicadoEntrada = i.req.parse_json()?;
        let id = ManterComunicadoUseCase { state: i.state }
            .criar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn atualizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_de(i.req)?;
        let entrada: ComunicadoEntrada = i.req.parse_json()?;
        ManterComunicadoUseCase { state: i.state }
            .atualizar(i.ctx, id, &entrada)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn publicar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ManterComunicadoUseCase { state: i.state }
            .publicar(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn retirar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ManterComunicadoUseCase { state: i.state }
            .retirar(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn url_imagem(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: ImagemEntrada = i.req.parse_json()?;
        let (key, url) = ManterComunicadoUseCase { state: i.state }
            .url_imagem(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::json(
            200,
            &json!({ "key": key, "url": url.url, "expira_em": fmt_utc(url.expires_at) }),
        ))
    })
}

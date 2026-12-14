use serde_json::json;
use uuid::Uuid;

use crate::application::ebd::{
    ConsultarChamadaUseCase, DetalharClasseUseCase, ListarClassesUseCase, MatricularUseCase,
    PacoteOfflineUseCase, RegistrarChamadaUseCase, SalvarClasseUseCase,
};
use crate::domain::ebd::{ChamadaEntrada, ClasseEntrada};
use crate::domain::rbac::Acao;
use crate::domain::shared::AppError;
use crate::presentation::http::{HttpRequest, HttpResponse};
use crate::presentation::router::{HandlerFuture, HandlerInput, Idem, Router};

pub fn register(r: &mut Router) {
    r.get("/api/ebd/classes", Acao::EbdConsultar, listar);
    r.post("/api/ebd/classes", Acao::EbdGerenciar, criar)
        .audita("ebd.classe_criar", "classe");
    r.get("/api/ebd/classes/{id}", Acao::EbdConsultar, detalhar);
    r.put("/api/ebd/classes/{id}", Acao::EbdGerenciar, atualizar)
        .audita("ebd.classe_editar", "classe");
    r.put(
        "/api/ebd/classes/{id}/matriculas/{membro_id}",
        Acao::EbdGerenciar,
        matricular,
    )
    .audita("ebd.matricular", "classe");
    r.delete(
        "/api/ebd/classes/{id}/matriculas/{membro_id}",
        Acao::EbdGerenciar,
        desmatricular,
    )
    .audita("ebd.desmatricular", "classe");
    r.get(
        "/api/ebd/classes/{id}/chamadas",
        Acao::EbdConsultar,
        historico,
    );
    r.get(
        "/api/ebd/classes/{id}/chamadas/{data}",
        Acao::EbdConsultar,
        consultar,
    );
    r.put(
        "/api/ebd/classes/{id}/chamadas/{data}",
        Acao::EbdRegistrarChamada,
        registrar,
    )
    .idempotency(Idem::Required)
    .audita("ebd.chamada", "classe");
    r.get("/api/ebd/offline-pacote", Acao::EbdRegistrarChamada, pacote);
}

/// Identificador malformado não existe.
fn id_do_caminho(req: &HttpRequest, nome: &str) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param(nome)?).map_err(|_| AppError::nao_encontrado())
}

fn listar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let classes = ListarClassesUseCase { state: i.state }
            .executar(i.ctx, i.escopo)
            .await?;
        Ok(HttpResponse::json(200, &json!({ "items": classes })))
    })
}

fn detalhar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let classe = DetalharClasseUseCase { state: i.state }
            .executar(i.ctx, i.escopo, id_do_caminho(i.req, "id")?)
            .await?;
        Ok(HttpResponse::json(200, &classe))
    })
}

fn criar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: ClasseEntrada = i.req.parse_json()?;
        let id = SalvarClasseUseCase { state: i.state }
            .criar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn atualizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let entrada: ClasseEntrada = i.req.parse_json()?;
        SalvarClasseUseCase { state: i.state }
            .atualizar(i.ctx, id, &entrada)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn matricular(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let classe = id_do_caminho(i.req, "id")?;
        let membro = id_do_caminho(i.req, "membro_id")?;
        MatricularUseCase { state: i.state }
            .matricular(i.ctx, classe, membro)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn desmatricular(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let classe = id_do_caminho(i.req, "id")?;
        let membro = id_do_caminho(i.req, "membro_id")?;
        MatricularUseCase { state: i.state }
            .desmatricular(i.ctx, classe, membro)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn historico(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let paginacao = i.req.paginacao()?;
        let (itens, total) = ConsultarChamadaUseCase { state: i.state }
            .historico(
                i.ctx,
                i.escopo,
                id,
                i64::from(paginacao.page_size),
                paginacao.offset(),
            )
            .await?;
        Ok(paginacao.envelope(&itens, total))
    })
}

fn consultar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let folha = ConsultarChamadaUseCase { state: i.state }
            .executar(
                i.ctx,
                i.escopo,
                id_do_caminho(i.req, "id")?,
                i.req.param("data")?,
            )
            .await?;
        Ok(HttpResponse::json(200, &folha))
    })
}

fn registrar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req, "id")?;
        let entrada: ChamadaEntrada = i.req.parse_json()?;
        let registrada = RegistrarChamadaUseCase { state: i.state }
            .executar(i.ctx, i.escopo, id, i.req.param("data")?, &entrada)
            .await?;
        Ok(HttpResponse::json(200, &registrada))
    })
}

fn pacote(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let pacote = PacoteOfflineUseCase { state: i.state }
            .executar(i.ctx, i.escopo)
            .await?;
        Ok(HttpResponse::json(200, &pacote))
    })
}

use uuid::Uuid;

use super::dto::{FichaCompletaDto, MembroDto, MembroItem};
use crate::application::membros::{
    AnonimizarMembroUseCase, AtualizarMembroUseCase, CadastrarMembroUseCase, DetalharMembroUseCase,
    ExportarDadosLgpdUseCase, Ficha, InativarMembroUseCase, PesquisarMembrosUseCase,
    ReativarMembroUseCase,
};
use crate::domain::membros::{Filtro, Vinculo};
use crate::domain::rbac::{Acao, Escopo, PermissaoPolicy};
use crate::domain::shared::{AppError, FieldError};
use crate::presentation::http::{HttpRequest, HttpResponse};
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/membros", Acao::MembroListar, listar);
    r.post("/api/membros", Acao::MembroEditar, criar)
        .audita("membro.criar", "membro");
    r.get("/api/membros/{id}", Acao::MembroListar, detalhar);
    r.put("/api/membros/{id}", Acao::MembroEditar, atualizar)
        .audita("membro.editar", "membro");
    r.post("/api/membros/{id}/inativacao", Acao::MembroEditar, inativar)
        .audita("membro.inativar", "membro");
    r.post("/api/membros/{id}/reativacao", Acao::MembroEditar, reativar)
        .audita("membro.reativar", "membro");
    r.post(
        "/api/membros/{id}/anonimizacao",
        Acao::MembroEditar,
        anonimizar,
    )
    .audita("membro.anonimizar", "membro");
    r.get(
        "/api/membros/{id}/exportacao-lgpd",
        Acao::MembroExportarLgpd,
        exportar,
    )
    .audita("membro.exportar", "membro");
}

/// Admin e Secretaria, únicos que veem e-mail e CPF mascarado de terceiros.
fn ve_contato(i: &HandlerInput<'_>) -> bool {
    PermissaoPolicy::escopo(i.ctx.perfil, Acao::MembroEditar) == Escopo::Global
}

/// Identificador malformado não existe.
fn id_do_caminho(req: &HttpRequest) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param("id")?).map_err(|_| AppError::nao_encontrado())
}

/// `?q=&situacao=ativos|inativos&vinculo=MEMBRO|CONGREGADO|VISITANTE`.
fn filtro(req: &HttpRequest, buscar_email: bool) -> Result<Filtro, AppError> {
    let ler = |nome: &str| {
        req.query
            .get(nome)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
    };
    let invalido = |campo| AppError::validacao(vec![FieldError::new(campo, "ERR_VALOR_INVALIDO")]);
    let ativo = match ler("situacao") {
        None | Some("todos") => None,
        Some("ativos") => Some(true),
        Some("inativos") => Some(false),
        Some(_) => return Err(invalido("situacao")),
    };
    let vinculo = ler("vinculo")
        .map(|v| Vinculo::parse(v).ok_or_else(|| invalido("vinculo")))
        .transpose()?;
    Ok(Filtro {
        busca: ler("q").map(|v| v.chars().take(120).collect()),
        buscar_email,
        ativo,
        vinculo,
    })
}

fn listar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let completo = ve_contato(&i);
        let paginacao = i.req.paginacao()?;
        let filtro = filtro(i.req, completo)?;
        let pagina = PesquisarMembrosUseCase { state: i.state }
            .executar(
                i.ctx,
                i.escopo,
                &filtro,
                i64::from(paginacao.page_size),
                paginacao.offset(),
            )
            .await?;
        let itens: Vec<MembroItem> = pagina
            .itens
            .into_iter()
            .map(|m| MembroItem::novo(m, completo))
            .collect();
        Ok(paginacao.envelope(&itens, pagina.total))
    })
}

fn detalhar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req)?;
        let sensivel = PermissaoPolicy::escopo(i.ctx.perfil, Acao::MembroVerSensivel);
        let ficha = DetalharMembroUseCase { state: i.state }
            .executar(i.ctx, i.escopo, sensivel, id)
            .await?;
        Ok(match ficha {
            Ficha::Completa(completa) => {
                let (cadastro, vinculos) = *completa;
                HttpResponse::json(200, &FichaCompletaDto { cadastro, vinculos })
            }
            Ficha::Basica(basico) => HttpResponse::json(200, &basico),
        })
    })
}

fn criar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let dto: MembroDto = i.req.parse_json()?;
        let id = CadastrarMembroUseCase { state: i.state }
            .executar(
                i.ctx,
                &dto.entrada(),
                dto.consentimento_lgpd_versao.as_deref(),
            )
            .await?;
        Ok(HttpResponse::created(id))
    })
}

fn atualizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_do_caminho(i.req)?;
        let dto: MembroDto = i.req.parse_json()?;
        AtualizarMembroUseCase { state: i.state }
            .executar(i.ctx, id, &dto.entrada())
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn inativar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        InativarMembroUseCase { state: i.state }
            .executar(i.ctx, id_do_caminho(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn reativar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ReativarMembroUseCase { state: i.state }
            .executar(i.ctx, id_do_caminho(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn anonimizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        AnonimizarMembroUseCase { state: i.state }
            .executar(i.ctx, id_do_caminho(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn exportar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let dados = ExportarDadosLgpdUseCase { state: i.state }
            .executar(i.ctx, i.escopo, id_do_caminho(i.req)?)
            .await?;
        Ok(HttpResponse::json(200, &dados))
    })
}

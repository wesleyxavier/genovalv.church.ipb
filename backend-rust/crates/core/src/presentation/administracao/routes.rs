//! `/api/usuarios`, `/api/auditoria`, `/api/relatorios` e `/api/configuracoes`
//! (spec `administracao`).

use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::application::administracao::{
    ManterUsuarioUseCase, autores, gravar_igreja, historico, igreja, relatorio, usuarios,
};
use crate::domain::administracao::IgrejaEntrada;
use crate::domain::rbac::Acao;
use crate::domain::shared::AppError;
use crate::infrastructure::sql::administracao::FiltroUsuarios;
use crate::presentation::http::{HttpRequest, HttpResponse};
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/usuarios", Acao::UsuarioGerenciar, listar);
    r.put(
        "/api/usuarios/{id}/perfil",
        Acao::UsuarioGerenciar,
        mudar_perfil,
    )
    .audita("usuario.permissao", "membro");
    r.post(
        "/api/usuarios/{id}/bloqueio",
        Acao::UsuarioGerenciar,
        bloquear,
    )
    .audita("usuario.bloquear", "membro");
    r.post(
        "/api/usuarios/{id}/desbloqueio",
        Acao::UsuarioGerenciar,
        desbloquear,
    )
    .audita("usuario.desbloquear", "membro");
    r.post(
        "/api/usuarios/{id}/revogacao",
        Acao::UsuarioGerenciar,
        revogar,
    )
    .audita("usuario.revogar", "membro");
    r.get("/api/auditoria", Acao::AuditoriaVer, listar_historico);
    r.get(
        "/api/auditoria/usuarios",
        Acao::AuditoriaVer,
        listar_autores,
    );
    r.get("/api/relatorios", Acao::RelatorioVer, obter_relatorio);
    r.get("/api/configuracoes", Acao::Sessao, obter_igreja);
    r.put(
        "/api/configuracoes",
        Acao::ConfiguracaoGerenciar,
        salvar_igreja,
    )
    .audita("configuracao.editar", "configuracao");
}

fn id_de(req: &HttpRequest) -> Result<Uuid, AppError> {
    Uuid::try_parse(req.param("id")?).map_err(|_| AppError::nao_encontrado())
}

/// Parâmetro de consulta preenchido.
fn consulta<'a>(req: &'a HttpRequest, nome: &str) -> Option<&'a str> {
    req.query
        .get(nome)
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
}

fn listar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let pagina = i.req.paginacao()?;
        let filtro = FiltroUsuarios {
            busca: consulta(i.req, "q").map(|v| v.chars().take(120).collect()),
            perfil: consulta(i.req, "perfil").map(str::to_string),
        };
        let (items, total) = usuarios(
            i.state,
            i.ctx,
            &filtro,
            i64::from(pagina.page_size),
            pagina.offset(),
        )
        .await?;
        Ok(pagina.envelope(&items, total))
    })
}

#[derive(Deserialize)]
struct PerfilDto {
    #[serde(default)]
    perfil: String,
}

fn mudar_perfil(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = id_de(i.req)?;
        let dto: PerfilDto = i.req.parse_json()?;
        ManterUsuarioUseCase { state: i.state }
            .mudar_perfil(i.ctx, id, &dto.perfil)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn bloquear(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ManterUsuarioUseCase { state: i.state }
            .bloquear(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn desbloquear(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ManterUsuarioUseCase { state: i.state }
            .desbloquear(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn revogar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        ManterUsuarioUseCase { state: i.state }
            .revogar_sessoes(i.ctx, id_de(i.req)?)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn listar_historico(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let pagina = i.req.paginacao()?;
        let (items, total) = historico(
            i.state,
            i.ctx,
            consulta(i.req, "dias"),
            consulta(i.req, "usuario"),
            i64::from(pagina.page_size),
            pagina.offset(),
        )
        .await?;
        Ok(pagina.envelope(&items, total))
    })
}

fn listar_autores(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let items: Vec<_> = autores(i.state, i.ctx)
            .await?
            .into_iter()
            .map(|(id, nome)| json!({ "id": id, "nome": nome }))
            .collect();
        Ok(HttpResponse::json(200, &json!({ "items": items })))
    })
}

fn obter_relatorio(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let r = relatorio(i.state, i.ctx, consulta(i.req, "mes")).await?;
        let total: i64 = r.membros.iter().map(|(_, n)| n).sum();
        let vinculos: Vec<_> = r
            .membros
            .iter()
            .map(|(vinculo, n)| json!({ "vinculo": vinculo, "total": n }))
            .collect();
        let eventos: Vec<_> = r
            .eventos
            .iter()
            .map(|e| {
                json!({ "id": e.id, "titulo": e.titulo, "inicio": e.inicio,
                        "estado": e.estado, "inscritos": e.total_inscritos })
            })
            .collect();
        let contribuicoes = r.contribuicoes.map(|linhas| {
            let total: i64 = linhas.iter().map(|(_, v)| v).sum();
            let fundos: Vec<_> = linhas
                .iter()
                .map(|(fundo, v)| json!({ "fundo": fundo, "total_centavos": v }))
                .collect();
            json!({ "total_centavos": total, "fundos": fundos })
        });
        Ok(HttpResponse::json(
            200,
            &json!({
                "mes": r.mes,
                "membros": { "total": total, "vinculos": vinculos },
                "eventos": eventos,
                "contribuicoes": contribuicoes,
            }),
        ))
    })
}

fn obter_igreja(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let dados = igreja(i.state, i.ctx).await?;
        let (nome, endereco) = dados.map_or((String::new(), None), |d| (d.nome, d.endereco));
        Ok(HttpResponse::json(
            200,
            &json!({ "nome": nome, "endereco": endereco }),
        ))
    })
}

fn salvar_igreja(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: IgrejaEntrada = i.req.parse_json()?;
        gravar_igreja(i.state, i.ctx, &entrada).await?;
        Ok(HttpResponse::no_content())
    })
}

//! `/api/perfil` e famílias (spec `perfil-membro`).

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::application::perfil::{
    AtualizarPerfilUseCase, DefinirFamiliaUseCase, FamiliaEntrada, ObterPerfilUseCase,
    listar_familias,
};
use crate::domain::rbac::Acao;
use crate::domain::shared::AppError;
use crate::presentation::http::HttpResponse;
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/perfil", Acao::PerfilProprio, obter);
    r.put("/api/perfil", Acao::PerfilProprio, atualizar);
    r.get("/api/familias", Acao::FamiliaGerenciar, familias);
    r.put(
        "/api/membros/{id}/familia",
        Acao::FamiliaGerenciar,
        definir_familia,
    );
}

/// Somente Dados Pessoais e Família da própria pessoa.
#[derive(Debug, Serialize)]
struct PerfilDto {
    id: String,
    nome_completo: String,
    nome_exibicao: String,
    perfil: String,
    email: Option<String>,
    telefone: Option<String>,
    data_nascimento: Option<String>,
    membro_desde: String,
    familia: Option<String>,
    familiares: Vec<String>,
}

fn obter(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let (cadastro, vinculos) = ObterPerfilUseCase { state: i.state }
            .executar(i.ctx)
            .await?;
        Ok(HttpResponse::json(
            200,
            &PerfilDto {
                id: cadastro.basico.id,
                nome_completo: cadastro.basico.nome_completo,
                nome_exibicao: cadastro.basico.nome_exibicao,
                perfil: cadastro.basico.perfil,
                email: cadastro.email,
                telefone: cadastro.telefone,
                data_nascimento: cadastro.data_nascimento,
                membro_desde: cadastro.created_at,
                familia: cadastro.familia,
                familiares: vinculos.familiares,
            },
        ))
    })
}

fn atualizar(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let campos: BTreeMap<String, Value> = i.req.parse_json()?;
        AtualizarPerfilUseCase { state: i.state }
            .executar(i.ctx, &campos)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn familias(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let items = listar_familias(i.state, i.ctx).await?;
        Ok(HttpResponse::json(200, &json!({ "items": items })))
    })
}

fn definir_familia(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let id = Uuid::try_parse(i.req.param("id")?).map_err(|_| AppError::nao_encontrado())?;
        let entrada: FamiliaEntrada = i.req.parse_json()?;
        DefinirFamiliaUseCase { state: i.state }
            .executar(i.ctx, id, &entrada)
            .await?;
        Ok(HttpResponse::no_content())
    })
}

//! `/api/painel` e `/api/aniversariantes` (spec `painel`).

use serde_json::json;

use crate::application::painel::{administrativo, aniversariantes, do_membro};
use crate::domain::rbac::Acao;
use crate::presentation::http::HttpResponse;
use crate::presentation::router::{HandlerFuture, HandlerInput, Router};

pub fn register(r: &mut Router) {
    r.get("/api/painel/membro", Acao::Sessao, membro);
    r.get(
        "/api/painel/administrativo",
        Acao::PainelAdministrativo,
        administracao,
    );
    r.get("/api/aniversariantes", Acao::AniversarianteVer, do_mes);
}

fn membro(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let painel = do_membro(i.state, i.ctx).await?;
        let comunicados: Vec<_> = painel
            .comunicados
            .iter()
            .map(|c| {
                let novo = c
                    .publica_em
                    .as_ref()
                    .is_some_and(|d| *d > painel.novos_desde);
                json!({ "id": c.id, "titulo": c.titulo, "data_publicacao": c.publica_em, "novo": novo })
            })
            .collect();
        Ok(HttpResponse::json(
            200,
            &json!({
                "eventos": painel.eventos,
                "inscricoes": painel.inscricoes,
                "comunicados": comunicados,
            }),
        ))
    })
}

fn administracao(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let c = administrativo(i.state, i.ctx).await?;
        // Tarefas derivadas dos dados: só aparecem quando há o que fazer.
        let tarefas: Vec<_> = [
            ("COMUNICADOS_RASCUNHO", c.comunicados_rascunho),
            ("EVENTOS_RASCUNHO", c.eventos_rascunho),
            ("CONVITES_SEM_USO", c.convites_sem_uso),
            ("AVISO_DA_SEMANA", i64::from(c.avisos_na_semana == 0)),
        ]
        .into_iter()
        .filter(|(_, total)| *total > 0)
        .map(|(tipo, total)| json!({ "tipo": tipo, "total": total }))
        .collect();
        Ok(HttpResponse::json(
            200,
            &json!({
                "membros": c.membros,
                "eventos": c.eventos,
                "avisos": c.avisos,
                "tarefas": tarefas,
            }),
        ))
    })
}

fn do_mes(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let mes = i.req.query.get("mes").map(String::as_str);
        let (mes, items) = aniversariantes(i.state, i.ctx, mes).await?;
        Ok(HttpResponse::json(
            200,
            &json!({ "mes": mes, "items": items }),
        ))
    })
}

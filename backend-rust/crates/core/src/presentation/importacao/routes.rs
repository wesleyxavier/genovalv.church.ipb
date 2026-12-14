use crate::application::importacao::ImportarLoteLegadoUseCase;
use crate::domain::importacao::LoteEntrada;
use crate::domain::rbac::Acao;
use crate::presentation::http::HttpResponse;
use crate::presentation::router::{HandlerFuture, HandlerInput, Idem, Router};

/// A permissão por tipo (membros ou saldos) é conferida no caso de uso.
pub fn register(r: &mut Router) {
    r.post("/api/importacao/lote", Acao::Importar, lote)
        .idempotency(Idem::Required)
        .audita("importacao.lote", "importacao");
}

/// A resposta traz somente contagens: nada de dado pessoal fica na idempotência.
fn lote(i: HandlerInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let entrada: LoteEntrada = i.req.parse_json()?;
        let resultado = ImportarLoteLegadoUseCase { state: i.state }
            .executar(i.ctx, &entrada)
            .await?;
        Ok(HttpResponse::json(200, &resultado))
    })
}

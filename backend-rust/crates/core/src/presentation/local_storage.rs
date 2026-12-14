//! Upload e download do storage local. A autorização é a própria URL assinada.

use super::http::{HttpRequest, HttpResponse, Method};
use super::router::{HandlerFuture, PublicInput, Router};
use crate::application::AppState;
use crate::domain::shared::AppError;
use crate::infrastructure::storage::{Assinado, LocalDiskStorageAdapter};

const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;
const PATTERN: &str = "/api/_local-storage/{*key}";

pub fn register(r: &mut Router) {
    r.public(Method::Put, PATTERN, upload)
        .raw_body(MAX_UPLOAD_BYTES);
    r.public(Method::Get, PATTERN, download);
}

/// Devolve o adapter e a chave quando a assinatura da query é válida.
fn autorizar<'a>(
    state: &'a AppState,
    req: &'a HttpRequest,
) -> Result<(&'a LocalDiskStorageAdapter, &'a str, u64, &'a str), AppError> {
    let adapter = state
        .local_storage
        .as_deref()
        .ok_or_else(AppError::nao_encontrado)?;
    let key = req.param("key")?;
    let query = |nome: &str| req.query.get(nome).map(String::as_str).unwrap_or_default();
    let max_bytes = query("max").parse().unwrap_or(0);
    let content_type = query("ct");
    let dados = Assinado {
        method: req.method.as_str(),
        key,
        expires: query("exp").parse().unwrap_or(0),
        max_bytes,
        content_type,
    };
    if !adapter.verificar(&dados, query("sig")) {
        return Err(AppError::acesso_negado());
    }
    Ok((adapter, key, max_bytes, content_type))
}

fn upload(i: PublicInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let (adapter, key, max_bytes, content_type) = autorizar(i.state, i.req)?;
        if i.req.header("content-type") != Some(content_type) {
            return Err(AppError::regra("ERR_ARQUIVO_INVALIDO"));
        }
        if i.req.body.len() as u64 > max_bytes {
            return Err(AppError::payload_grande());
        }
        // Escrita única: a URL ainda válida não troca um comprovante já anexado.
        if adapter.store.head(key).await?.is_some() {
            return Err(AppError::conflito("ERR_ARQUIVO_JA_ENVIADO"));
        }
        adapter
            .store
            .put(key, content_type, i.req.body.clone())
            .await?;
        Ok(HttpResponse::no_content())
    })
}

fn download(i: PublicInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        let (adapter, key, ..) = autorizar(i.state, i.req)?;
        let objeto = adapter
            .store
            .get(key)
            .await?
            .ok_or_else(AppError::nao_encontrado)?;
        let mut response = HttpResponse::empty(200)
            .header_value("content-type", &objeto.meta.content_type)
            .header_value("content-disposition", "attachment");
        response.body = objeto.bytes;
        Ok(response)
    })
}

use serde_json::json;

use super::http::{HttpResponse, Method};
use super::router::{HandlerFuture, PublicInput, Router};
use crate::application::ports::Stmt;

pub fn register(r: &mut Router) {
    r.public(Method::Get, "/api/health", health);
}

/// Confirma que a aplicação alcança o banco; `503` caso contrário.
fn health(i: PublicInput<'_>) -> HandlerFuture<'_> {
    Box::pin(async move {
        i.state.db.query(Stmt::new("SELECT 1")).await?;
        Ok(HttpResponse::json(200, &json!({ "status": "ok" })))
    })
}

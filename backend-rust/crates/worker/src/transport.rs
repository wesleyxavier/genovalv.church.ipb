use async_trait::async_trait;
use genova_core::application::ports::{HttpTransport, TransportError};
use wasm_bindgen::JsValue;
use worker::{Fetch, Headers, Method, Request, RequestInit};

/// `HttpTransport` sobre `fetch`.
pub struct FetchTransport;

async fn enviar(url: &str, bearer: &str, body: String) -> worker::Result<(u16, String)> {
    let headers = Headers::new();
    headers.set("content-type", "application/json")?;
    if !bearer.is_empty() {
        headers.set("authorization", &format!("Bearer {bearer}"))?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(JsValue::from_str(&body)));
    let mut response = Fetch::Request(Request::new_with_init(url, &init)?)
        .send()
        .await?;
    let text = response.text().await?;
    Ok((response.status_code(), text))
}

#[async_trait(?Send)]
impl HttpTransport for FetchTransport {
    async fn post_json(
        &self,
        url: &str,
        bearer: &str,
        body: String,
    ) -> Result<(u16, String), TransportError> {
        enviar(url, bearer, body).await.map_err(|_| TransportError)
    }
}

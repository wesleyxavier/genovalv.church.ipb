use std::collections::BTreeMap;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::domain::shared::{AppError, FieldError};

pub const SESSION_COOKIE: &str = "__Host-session";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Other,
}

impl Method {
    pub fn parse(value: &str) -> Self {
        match value {
            "GET" => Self::Get,
            "POST" => Self::Post,
            "PUT" => Self::Put,
            "PATCH" => Self::Patch,
            "DELETE" => Self::Delete,
            _ => Self::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Other => "OTHER",
        }
    }

    pub fn is_mutation(self) -> bool {
        matches!(self, Self::Post | Self::Put | Self::Patch | Self::Delete)
    }
}

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: Method,
    pub path: String,
    /// Preenchido pelo router a partir de `{nome}` no padrão.
    pub params: BTreeMap<String, String>,
    /// Já decodificada.
    pub query: BTreeMap<String, String>,
    /// Nomes em minúsculas.
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn new(method: Method, path: &str) -> Self {
        Self {
            method,
            path: path.to_string(),
            params: BTreeMap::new(),
            query: BTreeMap::new(),
            headers: BTreeMap::new(),
            body: Vec::new(),
        }
    }

    pub fn header_value(mut self, name: &str, value: &str) -> Self {
        self.headers.insert(name.to_lowercase(), value.to_string());
        self
    }

    pub fn query_value(mut self, name: &str, value: &str) -> Self {
        self.query.insert(name.to_string(), value.to_string());
        self
    }

    /// Define o corpo JSON e o `Content-Type`.
    pub fn json_body(mut self, body: &Value) -> Self {
        self.body = body.to_string().into_bytes();
        self.header_value("content-type", "application/json")
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }

    pub fn cookie(&self, name: &str) -> Option<&str> {
        self.header("cookie")?
            .split(';')
            .filter_map(|par| par.trim().split_once('='))
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v)
    }

    pub fn param(&self, name: &str) -> Result<&str, AppError> {
        self.params
            .get(name)
            .map(String::as_str)
            .ok_or_else(AppError::nao_encontrado)
    }

    pub fn parse_json<T: DeserializeOwned>(&self) -> Result<T, AppError> {
        serde_json::from_slice(&self.body).map_err(|_| AppError::json_invalido())
    }

    /// `?page=1&page_size=20` (máximo 100).
    pub fn paginacao(&self) -> Result<Paginacao, AppError> {
        let ler = |nome: &str, padrao: u32| -> Result<u32, AppError> {
            match self.query.get(nome) {
                None => Ok(padrao),
                Some(v) => v.parse().ok().filter(|n| *n >= 1).ok_or_else(|| {
                    AppError::validacao(vec![FieldError::new(nome, "ERR_VALOR_INVALIDO")])
                }),
            }
        };
        Ok(Paginacao {
            page: ler("page", 1)?,
            page_size: ler("page_size", 20)?.min(100),
        })
    }
}

/// Decodifica um segmento do caminho (`%C3%BA`); o runtime entrega o caminho codificado.
/// `None` quando a codificação é inválida.
pub fn decodificar_segmento(segmento: &str) -> Option<String> {
    let mut partes = segmento.split('%');
    let mut bytes = partes.next().unwrap_or_default().as_bytes().to_vec();
    for parte in partes {
        let hex = parte.get(..2)?;
        bytes.push(u8::from_str_radix(hex, 16).ok()?);
        bytes.extend_from_slice(&parte.as_bytes()[2..]);
    }
    String::from_utf8(bytes).ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paginacao {
    pub page: u32,
    pub page_size: u32,
}

impl Paginacao {
    pub fn offset(self) -> i64 {
        (i64::from(self.page) - 1) * i64::from(self.page_size)
    }

    /// Envelope de lista `{items, page, page_size, total}`.
    pub fn envelope<T: Serialize>(self, items: &[T], total: i64) -> HttpResponse {
        let body = json!({ "items": items, "page": self.page, "page_size": self.page_size, "total": total });
        HttpResponse::json(200, &body)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn empty(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn json<T: Serialize>(status: u16, value: &T) -> Self {
        let body = json!(value).to_string().into_bytes();
        Self {
            status,
            headers: Vec::new(),
            body,
        }
        .header_value("content-type", "application/json")
    }

    /// Criação: `201 {"id": ...}`.
    pub fn created(id: impl ToString) -> Self {
        Self::json(201, &json!({ "id": id.to_string() }))
    }

    pub fn no_content() -> Self {
        Self::empty(204)
    }

    pub fn header_value(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// Corpo como JSON, para testes e para a idempotência.
    pub fn body_json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

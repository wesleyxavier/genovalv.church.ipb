//! Router mínimo com segmentos `{nome}` e curinga final `{*nome}`.

use std::collections::BTreeMap;

use futures_util::future::LocalBoxFuture;

use super::http::{HttpRequest, HttpResponse, Method};
use crate::application::AppState;
use crate::domain::rbac::{Acao, Escopo};
use crate::domain::shared::{AppError, RequestContext};

/// Limite padrão de payload da API.
pub const MAX_BODY_BYTES: usize = 64 * 1024;

pub struct HandlerInput<'a> {
    pub state: &'a AppState,
    pub ctx: &'a RequestContext,
    pub escopo: Escopo,
    pub req: &'a HttpRequest,
}

/// Entrada de rota sem autenticação.
pub struct PublicInput<'a> {
    pub state: &'a AppState,
    pub req: &'a HttpRequest,
}

pub type HandlerFuture<'a> = LocalBoxFuture<'a, Result<HttpResponse, AppError>>;
pub type Handler = for<'a> fn(HandlerInput<'a>) -> HandlerFuture<'a>;
pub type PublicHandler = for<'a> fn(PublicInput<'a>) -> HandlerFuture<'a>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idem {
    None,
    Optional,
    Required,
}

#[derive(Clone, Copy)]
pub enum Access {
    Publico(PublicHandler),
    Protegido(Acao, Handler),
}

pub struct Route {
    pub method: Method,
    pub pattern: &'static str,
    pub access: Access,
    pub idem: Idem,
    pub max_body: usize,
    /// Corpo binário: dispensa `Content-Type: application/json`.
    pub raw_body: bool,
    /// `(acao, entidade)` gravadas no histórico quando a rota responde com sucesso.
    pub auditoria: Option<(&'static str, &'static str)>,
}

impl Route {
    pub fn idempotency(&mut self, idem: Idem) -> &mut Self {
        self.idem = idem;
        self
    }

    pub fn audita(&mut self, acao: &'static str, entidade: &'static str) -> &mut Self {
        self.auditoria = Some((acao, entidade));
        self
    }

    pub fn raw_body(&mut self, max_body: usize) -> &mut Self {
        self.raw_body = true;
        self.max_body = max_body;
        self
    }

    /// Parâmetros e quantidade de segmentos literais, quando o caminho casa.
    fn casar(&self, path: &str) -> Option<(usize, BTreeMap<String, String>)> {
        let mut params = BTreeMap::new();
        let mut literais = 0;
        let mut partes = path.split('/');
        for segmento in self.pattern.split('/') {
            if let Some(nome) = segmento
                .strip_prefix("{*")
                .and_then(|s| s.strip_suffix('}'))
            {
                let resto: Vec<&str> = partes.collect();
                let resto = resto.join("/");
                if resto.is_empty() {
                    return None;
                }
                params.insert(nome.to_string(), resto);
                return Some((literais, params));
            }
            let parte = partes.next()?;
            if let Some(nome) = segmento.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                if parte.is_empty() {
                    return None;
                }
                params.insert(nome.to_string(), parte.to_string());
            } else if segmento == parte {
                literais += 1;
            } else {
                return None;
            }
        }
        partes.next().is_none().then_some((literais, params))
    }
}

#[derive(Default)]
pub struct Router {
    routes: Vec<Route>,
}

impl Router {
    pub fn routes(&self) -> &[Route] {
        &self.routes
    }

    fn add(&mut self, method: Method, pattern: &'static str, access: Access) -> &mut Route {
        let idem = match access {
            Access::Protegido(..) if method.is_mutation() => Idem::Optional,
            _ => Idem::None,
        };
        let index = self.routes.len();
        self.routes.push(Route {
            method,
            pattern,
            access,
            idem,
            max_body: MAX_BODY_BYTES,
            raw_body: false,
            auditoria: None,
        });
        &mut self.routes[index]
    }

    pub fn get(&mut self, pattern: &'static str, acao: Acao, h: Handler) -> &mut Route {
        self.add(Method::Get, pattern, Access::Protegido(acao, h))
    }

    pub fn post(&mut self, pattern: &'static str, acao: Acao, h: Handler) -> &mut Route {
        self.add(Method::Post, pattern, Access::Protegido(acao, h))
    }

    pub fn put(&mut self, pattern: &'static str, acao: Acao, h: Handler) -> &mut Route {
        self.add(Method::Put, pattern, Access::Protegido(acao, h))
    }

    pub fn delete(&mut self, pattern: &'static str, acao: Acao, h: Handler) -> &mut Route {
        self.add(Method::Delete, pattern, Access::Protegido(acao, h))
    }

    pub fn public(
        &mut self,
        method: Method,
        pattern: &'static str,
        h: PublicHandler,
    ) -> &mut Route {
        self.add(method, pattern, Access::Publico(h))
    }

    /// Entre rotas que casam, vence a com mais segmentos literais.
    pub fn find(&self, method: Method, path: &str) -> Option<(&Route, BTreeMap<String, String>)> {
        self.routes
            .iter()
            .filter(|r| r.method == method)
            .filter_map(|r| {
                r.casar(path)
                    .map(|(literais, params)| (literais, r, params))
            })
            .max_by_key(|(literais, ..)| *literais)
            .map(|(_, r, params)| (r, params))
    }
}

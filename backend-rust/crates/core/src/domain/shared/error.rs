use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Value, json};

use crate::application::ports::{DbError, StorageError};

pub type Params = BTreeMap<String, Value>;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FieldError {
    pub field: String,
    pub code: &'static str,
    pub params: Params,
}

impl FieldError {
    pub fn new(field: &str, code: &'static str) -> Self {
        Self {
            field: field.to_string(),
            code,
            params: Params::new(),
        }
    }
}

/// Erro semântico da API. Nunca carrega texto humano nem dado pessoal.
#[derive(Debug, Clone, PartialEq)]
pub struct AppError {
    pub status: u16,
    pub code: &'static str,
    pub params: Params,
    pub fields: Vec<FieldError>,
}

impl AppError {
    pub fn new(status: u16, code: &'static str) -> Self {
        Self {
            status,
            code,
            params: Params::new(),
            fields: Vec::new(),
        }
    }

    pub fn param(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.params.insert(key.to_string(), value.into());
        self
    }

    pub fn json_invalido() -> Self {
        Self::new(400, "ERR_JSON_INVALIDO")
    }

    pub fn nao_autenticado() -> Self {
        Self::new(401, "ERR_NAO_AUTENTICADO")
    }

    pub fn acesso_negado() -> Self {
        Self::new(403, "ERR_ACESSO_NEGADO")
    }

    pub fn nao_encontrado() -> Self {
        Self::new(404, "ERR_NAO_ENCONTRADO")
    }

    pub fn conflito(code: &'static str) -> Self {
        Self::new(409, code)
    }

    pub fn payload_grande() -> Self {
        Self::new(413, "ERR_PAYLOAD_GRANDE")
    }

    /// Regra de negócio violada (422).
    pub fn regra(code: &'static str) -> Self {
        Self::new(422, code)
    }

    /// Falha de validação com erros por campo (422).
    pub fn validacao(fields: Vec<FieldError>) -> Self {
        Self {
            fields,
            ..Self::new(422, "ERR_VALIDACAO")
        }
    }

    pub fn interno() -> Self {
        Self::new(500, "ERR_INTERNO")
    }

    pub fn funcionalidade_desabilitada() -> Self {
        Self::new(501, "ERR_FUNCIONALIDADE_DESABILITADA")
    }

    pub fn banco_indisponivel() -> Self {
        Self::new(503, "ERR_BANCO_INDISPONIVEL")
    }

    /// Corpo JSON `{code, params, fields?, trace_id}`.
    pub fn to_body(&self, trace_id: &str) -> Value {
        let mut body = json!({ "code": self.code, "params": self.params, "trace_id": trace_id });
        if !self.fields.is_empty() {
            body["fields"] = json!(self.fields);
        }
        body
    }
}

/// Códigos emitidos por `RAISE(ABORT, ...)` nas migrations.
const TRIGGERS: [(&str, u16); 2] = [
    ("ERR_LANCAMENTO_IMUTAVEL", 422),
    ("ERR_COMPETENCIA_FECHADA", 409),
];

impl From<DbError> for AppError {
    fn from(err: DbError) -> Self {
        match err {
            DbError::Unique(_) => Self::conflito("ERR_CONFLITO"),
            DbError::Check(_) => Self::regra("ERR_RESTRICAO"),
            DbError::ForeignKey => Self::regra("ERR_REFERENCIA_INVALIDA"),
            DbError::Trigger(msg) => TRIGGERS
                .into_iter()
                .find(|(code, _)| msg.contains(code))
                .map_or_else(Self::interno, |(code, status)| Self::new(status, code)),
            DbError::Unavailable => Self::banco_indisponivel(),
            DbError::Protocol(_) => Self::interno(),
        }
    }
}

impl From<StorageError> for AppError {
    fn from(err: StorageError) -> Self {
        match err {
            StorageError::InvalidKey => Self::regra("ERR_ARQUIVO_INVALIDO"),
            StorageError::Unavailable => Self::interno(),
        }
    }
}

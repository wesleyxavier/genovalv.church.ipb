use std::rc::Rc;

use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbValue {
    Null,
    Integer(i64),
    Text(String),
}

impl From<i64> for DbValue {
    fn from(v: i64) -> Self {
        Self::Integer(v)
    }
}

impl From<bool> for DbValue {
    fn from(v: bool) -> Self {
        Self::Integer(i64::from(v))
    }
}

impl From<&str> for DbValue {
    fn from(v: &str) -> Self {
        Self::Text(v.to_string())
    }
}

impl From<String> for DbValue {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}

impl From<uuid::Uuid> for DbValue {
    fn from(v: uuid::Uuid) -> Self {
        Self::Text(v.to_string())
    }
}

impl<T: Into<DbValue>> From<Option<T>> for DbValue {
    fn from(v: Option<T>) -> Self {
        v.map_or(Self::Null, Into::into)
    }
}

/// SQL sempre parametrizado: entrada do usuário só entra por `bind`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    pub sql: String,
    pub args: Vec<DbValue>,
}

impl Stmt {
    pub fn new(sql: impl Into<String>) -> Self {
        Self {
            sql: sql.into(),
            args: Vec::new(),
        }
    }

    pub fn bind(mut self, value: impl Into<DbValue>) -> Self {
        self.args.push(value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    cols: Rc<[String]>,
    values: Vec<DbValue>,
}

impl Row {
    pub fn new(cols: Rc<[String]>, values: Vec<DbValue>) -> Self {
        Self { cols, values }
    }

    fn value(&self, name: &str) -> Result<&DbValue, DbError> {
        self.cols
            .iter()
            .position(|c| c == name)
            .and_then(|i| self.values.get(i))
            .ok_or_else(|| DbError::Protocol(format!("coluna ausente: {name}")))
    }

    pub fn opt_text(&self, name: &str) -> Result<Option<String>, DbError> {
        match self.value(name)? {
            DbValue::Null => Ok(None),
            DbValue::Text(v) => Ok(Some(v.clone())),
            DbValue::Integer(_) => Err(DbError::Protocol(format!("tipo inesperado: {name}"))),
        }
    }

    pub fn text(&self, name: &str) -> Result<String, DbError> {
        self.opt_text(name)?
            .ok_or_else(|| DbError::Protocol(format!("nulo inesperado: {name}")))
    }

    pub fn opt_int(&self, name: &str) -> Result<Option<i64>, DbError> {
        match self.value(name)? {
            DbValue::Null => Ok(None),
            DbValue::Integer(v) => Ok(Some(*v)),
            DbValue::Text(_) => Err(DbError::Protocol(format!("tipo inesperado: {name}"))),
        }
    }

    pub fn int(&self, name: &str) -> Result<i64, DbError> {
        self.opt_int(name)?
            .ok_or_else(|| DbError::Protocol(format!("nulo inesperado: {name}")))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueryResult {
    pub rows: Vec<Row>,
    pub rows_affected: u64,
}

/// As mensagens trazem somente nomes de colunas e códigos, nunca valores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbError {
    Unique(String),
    Check(String),
    ForeignKey,
    Trigger(String),
    Unavailable,
    Protocol(String),
}

#[async_trait(?Send)]
pub trait DbPort {
    async fn query(&self, stmt: Stmt) -> Result<QueryResult, DbError>;
    /// Um round trip, sem atomicidade.
    async fn batch(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError>;
    /// Atômico: ou todos os statements são confirmados, ou nenhum.
    async fn transaction(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError>;
}

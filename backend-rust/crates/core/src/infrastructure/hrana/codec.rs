use std::rc::Rc;

use serde_json::{Value, json};

use crate::application::ports::{DbError, DbValue, QueryResult, Row, Stmt};

fn encode_value(value: &DbValue) -> Value {
    match value {
        DbValue::Null => json!({ "type": "null" }),
        // Inteiros trafegam como string para não perder precisão.
        DbValue::Integer(v) => json!({ "type": "integer", "value": v.to_string() }),
        DbValue::Text(v) => json!({ "type": "text", "value": v }),
    }
}

pub(super) fn encode_stmt(stmt: &Stmt) -> Value {
    let args: Vec<Value> = stmt.args.iter().map(encode_value).collect();
    json!({ "sql": stmt.sql, "args": args, "want_rows": true })
}

fn protocolo() -> DbError {
    DbError::Protocol("resposta hrana inesperada".to_string())
}

fn decode_value(value: &Value) -> Result<DbValue, DbError> {
    match value["type"].as_str() {
        Some("null") => Ok(DbValue::Null),
        Some("integer") => {
            let v = value["value"].as_str().and_then(|v| v.parse().ok());
            v.map(DbValue::Integer).ok_or_else(protocolo)
        }
        Some("text") => value["value"]
            .as_str()
            .map(DbValue::from)
            .ok_or_else(protocolo),
        // float e blob não são usados pelo schema.
        _ => Err(protocolo()),
    }
}

pub(super) fn decode_result(result: &Value) -> Result<QueryResult, DbError> {
    let cols: Rc<[String]> = result["cols"]
        .as_array()
        .ok_or_else(protocolo)?
        .iter()
        .map(|c| c["name"].as_str().unwrap_or_default().to_string())
        .collect();
    let mut rows = Vec::new();
    for raw in result["rows"].as_array().ok_or_else(protocolo)? {
        let values = raw.as_array().ok_or_else(protocolo)?;
        let values = values
            .iter()
            .map(decode_value)
            .collect::<Result<Vec<_>, _>>()?;
        rows.push(Row::new(Rc::clone(&cols), values));
    }
    let rows_affected = result["affected_row_count"].as_u64().unwrap_or_default();
    Ok(QueryResult {
        rows,
        rows_affected,
    })
}

/// Traduz a mensagem do SQLite em erro semântico.
pub fn erro_sql(message: &str) -> DbError {
    let detalhe = |marca: &str| message.split(marca).nth(1).map(|s| s.trim().to_string());
    if let Some(cols) = detalhe("UNIQUE constraint failed:") {
        DbError::Unique(cols)
    } else if message.contains("FOREIGN KEY constraint failed") {
        DbError::ForeignKey
    } else if message.contains("CHECK constraint failed")
        || message.contains("NOT NULL constraint failed")
        || message.contains("cannot store")
    {
        DbError::Check("restricao".to_string())
    } else if let Some(code) = detalhe("ERR_") {
        let fim = code
            .find(|c: char| !(c.is_ascii_uppercase() || c == '_'))
            .unwrap_or(code.len());
        DbError::Trigger(format!("ERR_{}", &code[..fim]))
    } else {
        DbError::Protocol("erro sql".to_string())
    }
}

pub(super) fn decode_error(error: &Value) -> DbError {
    erro_sql(error["message"].as_str().unwrap_or_default())
}

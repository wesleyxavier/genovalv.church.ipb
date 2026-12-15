//! Cliente Hrana sobre HTTP (`POST /v2/pipeline`) para `sqld` e Turso.

mod codec;
mod db;

pub use codec::erro_sql;
pub use db::HranaDb;

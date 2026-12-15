//! HTTP agnóstico de runtime: tipos, router, pipeline e rotas por módulo.

pub mod administracao;
mod app;
pub mod auth;
pub mod celulas;
pub mod comunicados;
pub mod ebd;
pub mod escalas;
pub mod eventos;
pub mod financeiro;
mod health;
pub mod http;
pub mod importacao;
mod local_storage;
pub mod membros;
pub mod painel;
pub mod perfil;
pub mod router;

pub use app::{App, rotas};

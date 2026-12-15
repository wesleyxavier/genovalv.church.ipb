//! Suite única de testes do core. Um só binário evita que o llvm-cov conte
//! instâncias separadas do mesmo código. Cada fase adiciona o seu `mod` aqui.

mod administracao;
mod auth;
mod celulas;
mod comunicados;
mod domain;
mod ebd;
mod escalas;
mod eventos;
mod financeiro;
mod hrana;
mod importacao;
mod membros;
mod painel;
mod perfil;
mod pipeline;
mod rbac;
mod storage;

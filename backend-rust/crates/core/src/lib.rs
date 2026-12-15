//! Núcleo puro do Genova Church: domínio, casos de uso, SQL e apresentação HTTP.
//! Não depende de `worker-rs`; o crate `genova-worker` apenas adapta o runtime.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

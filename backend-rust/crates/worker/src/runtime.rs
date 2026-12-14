use chrono::{DateTime, Utc};
use genova_core::application::ports::{ClockPort, RandomPort};

pub struct WorkerClock;

impl ClockPort for WorkerClock {
    fn now_utc(&self) -> DateTime<Utc> {
        DateTime::from_timestamp_millis(worker::Date::now().as_millis() as i64).unwrap_or_default()
    }
}

pub struct WorkerRandom;

impl RandomPort for WorkerRandom {
    fn bytes(&self, len: usize) -> Vec<u8> {
        let mut out = vec![0; len];
        // Sem fonte segura não há token nem chave: abortar é a única saída correta.
        getrandom::fill(&mut out).expect("crypto.getRandomValues indisponivel");
        out
    }
}

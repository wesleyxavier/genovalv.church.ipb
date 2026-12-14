use chrono::{DateTime, Duration, NaiveDate, NaiveTime, SecondsFormat, Utc};

use super::AppError;

/// America/Sao_Paulo com offset fixo -03:00 (PRD D3, design D23).
const SAO_PAULO_OFFSET_HORAS: i64 = 3;

/// Formato canônico `YYYY-MM-DDTHH:MM:SSZ`; a ordem lexicográfica é a ordem temporal.
pub fn fmt_utc(instant: DateTime<Utc>) -> String {
    instant.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn parse_utc(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

fn sao_paulo(now: DateTime<Utc>) -> NaiveDate {
    (now - Duration::hours(SAO_PAULO_OFFSET_HORAS)).date_naive()
}

/// Data civil `YYYY-MM-DD` em São Paulo.
pub fn hoje_sao_paulo(now: DateTime<Utc>) -> String {
    sao_paulo(now).format("%Y-%m-%d").to_string()
}

pub fn data_iso_valida(value: &str) -> bool {
    value.len() == 10 && NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

/// Data e hora civis `YYYY-MM-DDTHH:MM` em São Paulo.
pub fn data_hora_sao_paulo(now: DateTime<Utc>) -> String {
    (now - Duration::hours(SAO_PAULO_OFFSET_HORAS))
        .format("%Y-%m-%dT%H:%M")
        .to_string()
}

/// Horário `HH:MM` de 00:00 a 23:59; a ordem lexicográfica é a ordem temporal.
pub fn horario_valido(value: &str) -> bool {
    value.len() == 5 && NaiveTime::parse_from_str(value, "%H:%M").is_ok()
}

/// Competência financeira `YYYY-MM`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Competencia(String);

impl Competencia {
    pub fn parse(value: &str) -> Result<Self, AppError> {
        if value.len() == 7 && data_iso_valida(&format!("{value}-01")) {
            Ok(Self(value.to_string()))
        } else {
            Err(AppError::regra("ERR_COMPETENCIA_INVALIDA"))
        }
    }

    pub fn atual(now: DateTime<Utc>) -> Self {
        Self(sao_paulo(now).format("%Y-%m").to_string())
    }

    pub fn futura(&self, now: DateTime<Utc>) -> bool {
        *self > Self::atual(now)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

//! Domínio de células: grupos, participantes e reunião semanal.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::shared::{
    AppError, FieldError, MoneyCentavos, data_iso_valida, hoje_sao_paulo, horario_valido,
    normalizar,
};

const MAX_QUANTIDADE: i64 = 10_000;
const MAX_PEDIDOS: usize = 1000;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CelulaEntrada {
    #[serde(default)]
    pub nome: String,
    #[serde(default)]
    pub lider_id: String,
    #[serde(default)]
    pub anfitriao_nome: String,
    pub dia_semana: Option<i64>,
    #[serde(default)]
    pub horario: String,
    /// Omitido no cadastro significa ativa.
    pub ativa: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosCelula {
    pub nome: String,
    pub lider_id: Uuid,
    pub anfitriao_nome: String,
    pub dia_semana: i64,
    pub horario: String,
    pub ativa: bool,
}

impl DadosCelula {
    pub fn validar(entrada: &CelulaEntrada) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let nome = normalizar(&entrada.nome);
        if !(2..=80).contains(&nome.chars().count()) {
            erros.push(FieldError::new("nome", "ERR_CELULA_NOME_INVALIDO"));
        }
        let lider = Uuid::try_parse(&entrada.lider_id).ok();
        if lider.is_none() {
            erros.push(FieldError::new("lider_id", "ERR_LIDER_INVALIDO"));
        }
        let anfitriao_nome = normalizar(&entrada.anfitriao_nome);
        if !(2..=100).contains(&anfitriao_nome.chars().count()) {
            erros.push(FieldError::new("anfitriao_nome", "ERR_ANFITRIAO_INVALIDO"));
        }
        let dia = entrada.dia_semana.filter(|d| (0..=6).contains(d));
        if dia.is_none() {
            erros.push(FieldError::new("dia_semana", "ERR_DIA_SEMANA_INVALIDO"));
        }
        if !horario_valido(&entrada.horario) {
            erros.push(FieldError::new("horario", "ERR_HORARIO_INVALIDO"));
        }
        match (lider, dia) {
            (Some(lider_id), Some(dia_semana)) if erros.is_empty() => Ok(Self {
                nome,
                lider_id,
                anfitriao_nome,
                dia_semana,
                horario: entrada.horario.clone(),
                ativa: entrada.ativa.unwrap_or(true),
            }),
            _ => Err(AppError::validacao(erros)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Celula {
    pub id: String,
    pub nome: String,
    pub lider_id: String,
    pub lider_nome: String,
    pub anfitriao_nome: String,
    pub dia_semana: i64,
    pub horario: String,
    pub ativa: bool,
    pub total_membros: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Participante {
    pub membro_id: String,
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CelulaDetalhe {
    #[serde(flatten)]
    pub celula: Celula,
    pub membros: Vec<Participante>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ReuniaoEntrada {
    #[serde(default)]
    pub data_reuniao: String,
    #[serde(default)]
    pub presentes_qtd: i64,
    #[serde(default)]
    pub visitantes_qtd: i64,
    #[serde(default)]
    pub oferta_centavos: i64,
    pub pedidos_oracao: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosReuniao {
    pub data_reuniao: String,
    pub presentes_qtd: i64,
    pub visitantes_qtd: i64,
    pub oferta_centavos: i64,
    pub pedidos_oracao: Option<String>,
}

impl DadosReuniao {
    pub fn validar(entrada: &ReuniaoEntrada, agora: DateTime<Utc>) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        if !data_iso_valida(&entrada.data_reuniao) {
            erros.push(FieldError::new("data_reuniao", "ERR_DATA_REUNIAO_INVALIDA"));
        } else if entrada.data_reuniao > hoje_sao_paulo(agora) {
            erros.push(FieldError::new("data_reuniao", "ERR_DATA_REUNIAO_FUTURA"));
        }
        for (campo, valor) in [
            ("presentes_qtd", entrada.presentes_qtd),
            ("visitantes_qtd", entrada.visitantes_qtd),
        ] {
            if !(0..=MAX_QUANTIDADE).contains(&valor) {
                erros.push(FieldError::new(campo, "ERR_VALOR_INVALIDO"));
            }
        }
        if MoneyCentavos::new(entrada.oferta_centavos).is_err() {
            erros.push(FieldError::new("oferta_centavos", "ERR_VALOR_INVALIDO"));
        }
        // Quebras de linha são preservadas: cada pedido costuma ocupar uma linha.
        let pedidos = entrada.pedidos_oracao.as_deref().unwrap_or_default().trim();
        if pedidos.chars().count() > MAX_PEDIDOS {
            erros.push(FieldError::new("pedidos_oracao", "ERR_PEDIDOS_LONGOS"));
        }
        if !erros.is_empty() {
            return Err(AppError::validacao(erros));
        }
        Ok(Self {
            data_reuniao: entrada.data_reuniao.clone(),
            presentes_qtd: entrada.presentes_qtd,
            visitantes_qtd: entrada.visitantes_qtd,
            oferta_centavos: entrada.oferta_centavos,
            pedidos_oracao: Some(pedidos.to_string()).filter(|p| !p.is_empty()),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reuniao {
    pub id: String,
    pub data_reuniao: String,
    pub presentes_qtd: i64,
    pub visitantes_qtd: i64,
    pub oferta_centavos: i64,
    pub pedidos_oracao: Option<String>,
}

/// Células visíveis: todas ou somente as que o usuário lidera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alcance {
    pub church_id: Uuid,
    pub lider: Option<Uuid>,
}

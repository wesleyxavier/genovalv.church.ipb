//! Regras dos eventos (spec `eventos`). Início e fim são data e hora civis de São Paulo
//! (`YYYY-MM-DDTHH:MM`): a ordem do texto é a ordem do tempo.

use serde::Deserialize;

use super::shared::{AppError, FieldError, data_iso_valida, horario_valido, normalizar};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventoEntrada {
    #[serde(default)]
    pub titulo: String,
    pub descricao: Option<String>,
    #[serde(default)]
    pub inicio: String,
    #[serde(default)]
    pub fim: String,
    pub local: Option<String>,
    pub responsavel: Option<String>,
    /// Somente na criação: publica na mesma operação.
    #[serde(default)]
    pub publicar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosEvento {
    pub titulo: String,
    pub descricao: Option<String>,
    pub inicio: String,
    pub fim: String,
    pub local: Option<String>,
    pub responsavel: Option<String>,
}

fn data_hora_valida(valor: &str) -> bool {
    valor
        .split_once('T')
        .is_some_and(|(data, hora)| data_iso_valida(data) && horario_valido(hora))
}

impl DadosEvento {
    pub fn validar(entrada: &EventoEntrada) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let titulo = normalizar(&entrada.titulo);
        if !(3..=120).contains(&titulo.chars().count()) {
            erros.push(FieldError::new("titulo", "ERR_TITULO_INVALIDO"));
        }
        let mut opcional = |campo: &str, valor: Option<&String>, max: usize| {
            let valor = valor.map(|v| v.trim()).filter(|v| !v.is_empty())?;
            if valor.chars().count() > max {
                erros.push(FieldError::new(campo, "ERR_TEXTO_LONGO"));
            }
            Some(valor.to_string())
        };
        let descricao = opcional("descricao", entrada.descricao.as_ref(), 2000);
        let local = opcional("local", entrada.local.as_ref(), 120);
        let responsavel = opcional("responsavel", entrada.responsavel.as_ref(), 120);
        let inicio_ok = data_hora_valida(&entrada.inicio);
        if !inicio_ok {
            erros.push(FieldError::new("inicio", "ERR_DATA_HORA_INVALIDA"));
        }
        if !data_hora_valida(&entrada.fim) {
            erros.push(FieldError::new("fim", "ERR_DATA_HORA_INVALIDA"));
        } else if inicio_ok && entrada.fim < entrada.inicio {
            erros.push(FieldError::new("fim", "ERR_FIM_ANTES_DO_INICIO"));
        }
        if !erros.is_empty() {
            return Err(AppError::validacao(erros));
        }
        Ok(Self {
            titulo,
            descricao,
            inicio: entrada.inicio.clone(),
            fim: entrada.fim.clone(),
            local,
            responsavel,
        })
    }
}

/// Primeiro instante do mês `YYYY-MM` e do mês seguinte.
pub fn limites_do_mes(mes: &str) -> Option<(String, String)> {
    if mes.len() != 7 || !data_iso_valida(&format!("{mes}-01")) {
        return None;
    }
    let (ano, numero) = mes.split_once('-')?;
    let (ano, numero): (u32, u32) = (ano.parse().ok()?, numero.parse().ok()?);
    let (ano_seguinte, seguinte) = if numero == 12 {
        (ano + 1, 1)
    } else {
        (ano, numero + 1)
    };
    Some((
        format!("{mes}-01T00:00"),
        format!("{ano_seguinte:04}-{seguinte:02}-01T00:00"),
    ))
}

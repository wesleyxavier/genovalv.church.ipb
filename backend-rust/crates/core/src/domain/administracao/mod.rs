//! Regras da administração (spec `administracao`) e do painel (spec `painel`).

use serde::Deserialize;

use super::shared::{AppError, FieldError, data_iso_valida, normalizar};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct IgrejaEntrada {
    #[serde(default)]
    pub nome: String,
    pub endereco: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosIgreja {
    pub nome: String,
    pub endereco: Option<String>,
}

impl DadosIgreja {
    pub fn validar(entrada: &IgrejaEntrada) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let nome = normalizar(&entrada.nome);
        if !(2..=120).contains(&nome.chars().count()) {
            erros.push(FieldError::new("nome", "ERR_IGREJA_NOME_INVALIDO"));
        }
        let endereco = entrada
            .endereco
            .as_deref()
            .map(normalizar)
            .filter(|v| !v.is_empty());
        if endereco.as_ref().is_some_and(|v| v.chars().count() > 200) {
            erros.push(FieldError::new("endereco", "ERR_TEXTO_LONGO"));
        }
        if !erros.is_empty() {
            return Err(AppError::validacao(erros));
        }
        Ok(Self { nome, endereco })
    }
}

/// Dia em que o aniversário `AAAA-MM-DD` é comemorado em `ano`: 29/02 passa para 01/03
/// quando o ano não é bissexto. Devolve a data e a idade completada.
pub fn comemoracao(nascimento: &str, ano: i32) -> Option<(String, i32)> {
    let nascimento_ano: i32 = nascimento.get(..4)?.parse().ok()?;
    let data = format!("{ano:04}-{}", nascimento.get(5..)?);
    let data = if data_iso_valida(&data) {
        data
    } else {
        format!("{ano:04}-03-01")
    };
    Some((data, ano - nascimento_ano))
}

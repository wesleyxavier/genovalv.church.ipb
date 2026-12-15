//! Regras dos comunicados (spec `comunicados`). Datas são civis de São Paulo (`YYYY-MM-DD`).

use serde::Deserialize;
use uuid::Uuid;

use super::shared::{AppError, FieldError, data_iso_valida, normalizar};

pub const MAX_IMAGEM_BYTES: u64 = 2 * 1024 * 1024;

/// Tipos aceitos de imagem e a extensão da chave. SVG fica fora: pode carregar script.
const TIPOS_IMAGEM: [(&str, &str); 3] = [
    ("image/png", "png"),
    ("image/jpeg", "jpg"),
    ("image/webp", "webp"),
];

pub fn extensao_da_imagem(content_type: &str) -> Option<&'static str> {
    TIPOS_IMAGEM
        .iter()
        .find(|(tipo, _)| *tipo == content_type)
        .map(|(_, extensao)| *extensao)
}

/// Imagens de uma igreja ficam sob o mesmo prefixo.
pub fn prefixo_imagens(church_id: Uuid) -> String {
    format!("comunicados/{church_id}/")
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ImagemEntrada {
    #[serde(default)]
    pub content_type: String,
    #[serde(default)]
    pub tamanho_bytes: u64,
}

impl ImagemEntrada {
    /// Devolve a extensão quando tipo e tamanho são aceitos.
    pub fn validar(&self) -> Result<&'static str, AppError> {
        let mut erros = Vec::new();
        let extensao = extensao_da_imagem(&self.content_type);
        if extensao.is_none() {
            erros.push(FieldError::new("content_type", "ERR_IMAGEM_TIPO"));
        }
        if !(1..=MAX_IMAGEM_BYTES).contains(&self.tamanho_bytes) {
            erros.push(FieldError::new("tamanho_bytes", "ERR_IMAGEM_TAMANHO"));
        }
        match extensao {
            Some(extensao) if erros.is_empty() => Ok(extensao),
            _ => Err(AppError::validacao(erros)),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ComunicadoEntrada {
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub conteudo: String,
    pub data_publicacao: Option<String>,
    pub validade: Option<String>,
    pub imagem_key: Option<String>,
    /// Somente na criação: publica na mesma operação.
    #[serde(default)]
    pub publicar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosComunicado {
    pub titulo: String,
    pub conteudo: String,
    pub publica_em: Option<String>,
    pub expira_em: Option<String>,
    pub imagem_key: Option<String>,
}

fn preenchido(valor: Option<&String>) -> Option<String> {
    valor
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

impl DadosComunicado {
    /// `publica_padrao` vale quando a data não vem: hoje ao publicar, ou a data já gravada.
    pub fn validar(
        entrada: &ComunicadoEntrada,
        hoje: &str,
        publica_padrao: Option<String>,
    ) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let titulo = normalizar(&entrada.titulo);
        if !(3..=120).contains(&titulo.chars().count()) {
            erros.push(FieldError::new("titulo", "ERR_TITULO_INVALIDO"));
        }
        let conteudo = entrada.conteudo.trim().to_string();
        if !(1..=5000).contains(&conteudo.chars().count()) {
            erros.push(FieldError::new("conteudo", "ERR_CONTEUDO_INVALIDO"));
        }
        let publica_em = preenchido(entrada.data_publicacao.as_ref()).or(publica_padrao);
        if publica_em.as_deref().is_some_and(|d| !data_iso_valida(d)) {
            erros.push(FieldError::new("data_publicacao", "ERR_DATA_INVALIDA"));
        }
        let expira_em = preenchido(entrada.validade.as_ref());
        let inicio = publica_em.as_deref().unwrap_or(hoje);
        if expira_em
            .as_deref()
            .is_some_and(|d| !data_iso_valida(d) || d < inicio)
        {
            erros.push(FieldError::new("validade", "ERR_VALIDADE_INVALIDA"));
        }
        if !erros.is_empty() {
            return Err(AppError::validacao(erros));
        }
        Ok(Self {
            titulo,
            conteudo,
            publica_em,
            expira_em,
            imagem_key: preenchido(entrada.imagem_key.as_ref()),
        })
    }
}

/// O que a tela mostra: o estado gravado combinado com as datas.
pub fn situacao(
    estado: &str,
    publica_em: Option<&str>,
    expira_em: Option<&str>,
    hoje: &str,
) -> &'static str {
    match estado {
        "RASCUNHO" => "RASCUNHO",
        "RETIRADO" => "RETIRADO",
        _ if expira_em.is_some_and(|d| d < hoje) => "EXPIRADO",
        _ if publica_em.is_some_and(|d| d > hoje) => "AGENDADO",
        _ => "PUBLICADO",
    }
}

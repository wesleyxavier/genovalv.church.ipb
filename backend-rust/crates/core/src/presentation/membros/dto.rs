//! DTOs de membros. O conteúdo da resposta depende do perfil (design D5).

use serde::{Deserialize, Serialize};

use crate::domain::membros::{MembroBasico, MembroCompleto, MembroEntrada, MembroResumo, Vinculos};
use crate::domain::shared::Cpf;

#[derive(Debug, Deserialize)]
pub struct MembroDto {
    #[serde(default)]
    pub nome_completo: String,
    #[serde(default)]
    pub nome_exibicao: String,
    pub cpf: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub data_batismo: Option<String>,
    pub data_nascimento: Option<String>,
    pub perfil: Option<String>,
    pub vinculo: Option<String>,
    /// Somente no cadastro.
    pub consentimento_lgpd_versao: Option<String>,
}

impl MembroDto {
    pub fn entrada(&self) -> MembroEntrada {
        MembroEntrada {
            nome_completo: self.nome_completo.clone(),
            nome_exibicao: self.nome_exibicao.clone(),
            cpf: self.cpf.clone(),
            telefone: self.telefone.clone(),
            email: self.email.clone(),
            data_batismo: self.data_batismo.clone(),
            data_nascimento: self.data_nascimento.clone(),
            perfil: self.perfil.clone(),
            vinculo: self.vinculo.clone(),
        }
    }
}

/// Item da lista. E-mail, CPF mascarado e família só para Admin e Secretaria.
#[derive(Debug, Serialize)]
pub struct MembroItem {
    #[serde(flatten)]
    pub basico: MembroBasico,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpf_mascarado: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub familia: Option<String>,
}

impl MembroItem {
    pub fn novo(resumo: MembroResumo, completo: bool) -> Self {
        let cpf_mascarado = resumo
            .cpf
            .and_then(|cpf| Cpf::parse(&cpf).ok())
            .map(|cpf| cpf.mascarado());
        Self {
            basico: resumo.basico,
            email: resumo.email.filter(|_| completo),
            cpf_mascarado: cpf_mascarado.filter(|_| completo),
            familia: resumo.familia.filter(|_| completo),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FichaCompletaDto {
    #[serde(flatten)]
    pub cadastro: MembroCompleto,
    pub vinculos: Vinculos,
}

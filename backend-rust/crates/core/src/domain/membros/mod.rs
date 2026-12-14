//! Domínio de membros e LGPD: validação, consentimento, retenção e contrato do repositório.

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::rbac::{Escopo, Perfil};
use crate::domain::shared::{
    AppError, Cpf, Email, FieldError, data_iso_valida, fmt_utc, hoje_sao_paulo, normalizar,
};

/// Versão vigente do termo (design D15).
pub const CONSENTIMENTO_VERSAO: &str = "1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vinculo {
    Membro,
    Congregado,
    Visitante,
}

impl Vinculo {
    /// Mesmo texto do `CHECK` de `membros.vinculo`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Membro => "MEMBRO",
            Self::Congregado => "CONGREGADO",
            Self::Visitante => "VISITANTE",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Membro, Self::Congregado, Self::Visitante]
            .into_iter()
            .find(|v| v.as_str() == value)
    }

    /// Instante a partir do qual o ex-membro é anonimizado (PRD F6).
    pub fn retencao_ate(self, inativado_em: DateTime<Utc>) -> String {
        let dias = match self {
            Self::Membro | Self::Congregado => 730,
            Self::Visitante => 180,
        };
        fmt_utc(inativado_em + Duration::days(dias))
    }
}

/// Aceite do termo LGPD: a versão vem do cliente e o instante, do servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermoConsentimento {
    pub versao: String,
    pub em: String,
}

impl TermoConsentimento {
    pub fn aceitar(versao: Option<&str>, agora: DateTime<Utc>) -> Result<Self, AppError> {
        match versao {
            Some(CONSENTIMENTO_VERSAO) => Ok(Self {
                versao: CONSENTIMENTO_VERSAO.to_string(),
                em: fmt_utc(agora),
            }),
            _ => Err(AppError::regra("ERR_CONSENTIMENTO_OBRIGATORIO")),
        }
    }
}

/// Entrada bruta do cadastro. Texto vazio em campo opcional significa "sem valor".
#[derive(Debug, Clone, Default)]
pub struct MembroEntrada {
    pub nome_completo: String,
    pub nome_exibicao: String,
    pub cpf: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub data_batismo: Option<String>,
    pub data_nascimento: Option<String>,
    pub perfil: Option<String>,
    pub vinculo: Option<String>,
}

/// Dados validados e normalizados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosMembro {
    pub nome_completo: String,
    pub nome_exibicao: String,
    pub cpf: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub data_batismo: Option<String>,
    pub data_nascimento: Option<String>,
    pub perfil: Perfil,
    pub vinculo: Vinculo,
}

fn opcional(valor: &Option<String>) -> Option<&str> {
    valor.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

/// Data civil válida, não futura e a partir de 1900.
pub fn data_nascimento_valida(data: &str, agora: DateTime<Utc>) -> bool {
    data_iso_valida(data) && data >= "1900-01-01" && data <= hoje_sao_paulo(agora).as_str()
}

/// Somente dígitos, com DDD: de 10 a 13.
pub fn telefone(valor: &str) -> Option<String> {
    let permitido = valor
        .chars()
        .all(|c| c.is_ascii_digit() || " ()-+".contains(c));
    let digitos: String = valor.chars().filter(char::is_ascii_digit).collect();
    (permitido && (10..=13).contains(&digitos.len())).then_some(digitos)
}

impl DadosMembro {
    /// Valida todos os campos e acumula um erro por campo inválido.
    /// `perfil_atual` e `vinculo_atual` valem quando a entrada os omite.
    pub fn validar(
        entrada: &MembroEntrada,
        perfil_atual: Perfil,
        vinculo_atual: Vinculo,
        agora: DateTime<Utc>,
    ) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let mut invalido = |campo: &str, codigo| erros.push(FieldError::new(campo, codigo));

        let nome_completo = normalizar(&entrada.nome_completo);
        if !(3..=120).contains(&nome_completo.chars().count()) {
            invalido("nome_completo", "ERR_NOME_INVALIDO");
        }
        let nome_exibicao = normalizar(&entrada.nome_exibicao);
        if !(2..=60).contains(&nome_exibicao.chars().count()) {
            invalido("nome_exibicao", "ERR_NOME_EXIBICAO_INVALIDO");
        }
        let cpf = opcional(&entrada.cpf).and_then(|v| match Cpf::parse(v) {
            Ok(cpf) => Some(cpf.as_str().to_string()),
            Err(e) => {
                invalido("cpf", e.code);
                None
            }
        });
        let email = opcional(&entrada.email).and_then(|v| match Email::parse(v) {
            Ok(email) => Some(email.as_str().to_string()),
            Err(e) => {
                invalido("email", e.code);
                None
            }
        });
        let fone = opcional(&entrada.telefone).and_then(|v| {
            let fone = telefone(v);
            if fone.is_none() {
                invalido("telefone", "ERR_TELEFONE_INVALIDO");
            }
            fone
        });
        let data_batismo = opcional(&entrada.data_batismo).map(str::to_string);
        if let Some(data) = &data_batismo
            && (!data_iso_valida(data) || *data > hoje_sao_paulo(agora))
        {
            invalido("data_batismo", "ERR_DATA_BATISMO_INVALIDA");
        }
        let data_nascimento = opcional(&entrada.data_nascimento).map(str::to_string);
        if let Some(data) = &data_nascimento
            && !data_nascimento_valida(data, agora)
        {
            invalido("data_nascimento", "ERR_DATA_NASCIMENTO_INVALIDA");
        }
        let perfil = opcional(&entrada.perfil).map_or(Some(perfil_atual), Perfil::parse);
        if perfil.is_none() {
            invalido("perfil", "ERR_PERFIL_INVALIDO");
        }
        let vinculo = opcional(&entrada.vinculo).map_or(Some(vinculo_atual), Vinculo::parse);
        if vinculo.is_none() {
            invalido("vinculo", "ERR_VINCULO_INVALIDO");
        }

        match (perfil, vinculo) {
            (Some(perfil), Some(vinculo)) if erros.is_empty() => Ok(Self {
                nome_completo,
                nome_exibicao,
                cpf,
                telefone: fone,
                email,
                data_batismo,
                data_nascimento,
                perfil,
                vinculo,
            }),
            _ => Err(AppError::validacao(erros)),
        }
    }
}

/// Situação atual usada pelas regras de proteção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Situacao {
    pub perfil: Perfil,
    pub vinculo: Vinculo,
    pub ativo: bool,
    pub anonimizado: bool,
}

/// Dados básicos (design D5), os únicos entregues a perfis de escopo restrito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MembroBasico {
    pub id: String,
    pub nome_completo: String,
    pub nome_exibicao: String,
    pub perfil: String,
    pub vinculo: String,
    pub ativo: bool,
}

/// Linha da lista antes da máscara por perfil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MembroResumo {
    pub basico: MembroBasico,
    pub email: Option<String>,
    pub cpf: Option<String>,
    pub familia: Option<String>,
}

/// Cadastro completo. Só sai do backend com auditoria (PRD F3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MembroCompleto {
    #[serde(flatten)]
    pub basico: MembroBasico,
    pub cpf: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub data_batismo: Option<String>,
    pub consentimento_lgpd_versao: String,
    pub consentimento_lgpd_em: String,
    pub retencao_ate: Option<String>,
    pub anonimizado_em: Option<String>,
    pub created_at: String,
    pub data_nascimento: Option<String>,
    pub familia_id: Option<String>,
    pub familia: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Vinculos {
    pub turmas: Vec<String>,
    pub celulas: Vec<String>,
    pub ministerios: Vec<String>,
    /// Nomes das outras pessoas da mesma família.
    pub familiares: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Presenca {
    pub data_aula: String,
    pub classe: String,
    pub presente: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contribuicao {
    pub data: String,
    pub competencia: String,
    pub fundo: String,
    pub categoria: String,
    pub tipo: String,
    pub valor_centavos: i64,
    pub estornado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exportacao {
    pub gerado_em: String,
    pub cadastro: MembroCompleto,
    pub vinculos: Vinculos,
    pub presencas: Vec<Presenca>,
    pub contribuicoes: Vec<Contribuicao>,
}

/// Alcance de leitura de um usuário autenticado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alcance {
    pub church_id: Uuid,
    pub user_id: Uuid,
    pub escopo: Escopo,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filtro {
    /// Texto literal: `%`, `_` e aspas não têm efeito especial.
    pub busca: Option<String>,
    /// E-mail entra na busca somente para quem pode vê-lo.
    pub buscar_email: bool,
    pub ativo: Option<bool>,
    pub vinculo: Option<Vinculo>,
}

/// Registro de `auditoria_acesso_dados`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acesso {
    pub id: Uuid,
    pub church_id: Uuid,
    pub ator: Uuid,
    pub alvo: Uuid,
    pub trace_id: String,
    pub em: String,
}

#[async_trait(?Send)]
pub trait MembroRepository {
    /// Página da lista e total, já filtrados pelo alcance.
    async fn pesquisar(
        &self,
        alcance: Alcance,
        filtro: &Filtro,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<MembroResumo>, i64), AppError>;
    /// Dados básicos, somente dentro do alcance.
    async fn basico(&self, alcance: Alcance, id: Uuid) -> Result<Option<MembroBasico>, AppError>;
    /// Lê o cadastro completo e grava a auditoria na mesma transação.
    async fn ficha_auditada(
        &self,
        acesso: &Acesso,
    ) -> Result<Option<(MembroCompleto, Vinculos)>, AppError>;
    async fn exportar_auditado(&self, acesso: &Acesso) -> Result<Option<Exportacao>, AppError>;
    async fn situacao(&self, church_id: Uuid, id: Uuid) -> Result<Option<Situacao>, AppError>;
    async fn criar(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosMembro,
        termo: &TermoConsentimento,
    ) -> Result<(), AppError>;
    /// `false` quando a escrita deixaria a igreja sem Admin ativo.
    async fn atualizar(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosMembro,
        agora: &str,
    ) -> Result<bool, AppError>;
    /// `false` quando o alvo é o último Admin ativo.
    async fn inativar(
        &self,
        church_id: Uuid,
        id: Uuid,
        retencao_ate: &str,
        agora: &str,
    ) -> Result<bool, AppError>;
    async fn reativar(&self, church_id: Uuid, id: Uuid, agora: &str) -> Result<(), AppError>;
    /// `false` quando o alvo é o último Admin ativo.
    async fn anonimizar(&self, church_id: Uuid, id: Uuid, agora: &str) -> Result<bool, AppError>;
    /// Anonimiza ex-membros com retenção vencida e devolve a quantidade.
    async fn anonimizar_vencidos(&self, church_id: Uuid, agora: &str) -> Result<u64, AppError>;
}

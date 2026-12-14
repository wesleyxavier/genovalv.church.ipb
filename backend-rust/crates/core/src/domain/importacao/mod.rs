//! Domínio da importação de legado (PRD §6.3): envelope do lote e validação das linhas,
//! reutilizando as regras de membros e do financeiro.

use chrono::{DateTime, Utc};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::domain::financeiro::{Fundo, MesFechadoPolicy};
use crate::domain::membros::{DadosMembro, MembroEntrada, Vinculo};
use crate::domain::rbac::{Acao, Perfil};
use crate::domain::shared::{
    AppError, Competencia, FieldError, MoneyCentavos, UuidV7, data_iso_valida, hoje_sao_paulo,
    normalizar,
};

/// Registros por lote (PRD §6.3).
pub const MAX_LOTE: usize = 50;
/// 5.000 linhas em lotes de 50 (design D30).
pub const MAX_LOTE_SEQ: i64 = 100;
pub const CATEGORIA_SALDO_INICIAL: &str = "SALDO_INICIAL";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoImportacao {
    Membros,
    Saldos,
}

impl TipoImportacao {
    /// Mesmo texto do `CHECK` de `importacao_lotes.tipo`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Membros => "MEMBROS",
            Self::Saldos => "SALDOS",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Membros, Self::Saldos]
            .into_iter()
            .find(|t| t.as_str() == value)
    }

    /// Permissão exigida para o tipo (PRD §5).
    pub fn acao(self) -> Acao {
        match self {
            Self::Membros => Acao::ImportarMembros,
            Self::Saldos => Acao::ImportarSaldos,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct LoteEntrada {
    pub import_id: String,
    pub lote_seq: i64,
    pub tipo: String,
    pub registros: Vec<Value>,
}

/// Envelope conferido: identificação, tamanho e hash do conteúdo.
#[derive(Debug, Clone, PartialEq)]
pub struct Lote {
    pub import_id: Uuid,
    pub lote_seq: i64,
    pub tipo: TipoImportacao,
    /// SHA-256 do tipo e dos registros; as chaves de objetos saem ordenadas.
    pub hash: String,
}

impl Lote {
    pub fn validar(entrada: &LoteEntrada, tipo: TipoImportacao) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let import_id = UuidV7::parse(&entrada.import_id).ok().map(UuidV7::get);
        if import_id.is_none() {
            erros.push(FieldError::new("import_id", "ERR_ID_INVALIDO"));
        }
        if !(1..=MAX_LOTE_SEQ).contains(&entrada.lote_seq) {
            erros.push(FieldError::new("lote_seq", "ERR_VALOR_INVALIDO"));
        }
        if !(1..=MAX_LOTE).contains(&entrada.registros.len()) {
            erros.push(FieldError::new("registros", "ERR_LOTE_TAMANHO"));
        }
        let Some(import_id) = import_id.filter(|_| erros.is_empty()) else {
            return Err(AppError::validacao(erros));
        };
        let conteudo = json!([tipo.as_str(), entrada.registros]).to_string();
        let hash = Sha256::digest(conteudo.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok(Self {
            import_id,
            lote_seq: entrada.lote_seq,
            tipo,
            hash,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ResultadoLote {
    pub lote_seq: i64,
    pub inseridos: i64,
    pub ignorados: i64,
}

/// Linha de membro como o navegador envia. Colunas desconhecidas, inclusive `perfil`,
/// são ignoradas (design D27).
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RegistroMembro {
    pub linha: i64,
    pub nome_completo: String,
    pub nome_exibicao: String,
    pub cpf: Option<String>,
    pub telefone: Option<String>,
    pub email: Option<String>,
    pub data_batismo: Option<String>,
    pub vinculo: Option<String>,
    pub consentimento_em: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MembroImportado {
    pub linha: i64,
    pub dados: DadosMembro,
    /// Instante do aceite registrado no sistema anterior.
    pub consentimento_em: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RegistroSaldo {
    pub linha: i64,
    /// Código do fundo (`GERAL`, `MISSOES`...).
    pub fundo: String,
    pub competencia: String,
    pub valor_centavos: Value,
    pub descricao: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaldoImportado {
    pub linha: i64,
    pub fundo_id: String,
    pub competencia: Competencia,
    pub valor_centavos: i64,
    pub descricao: String,
}

fn registros<T: DeserializeOwned>(valores: &[Value]) -> Result<Vec<T>, AppError> {
    valores
        .iter()
        .map(|v| serde_json::from_value(v.clone()).map_err(|_| AppError::json_invalido()))
        .collect()
}

fn erro_de_linha(mut erro: FieldError, linha: i64) -> FieldError {
    erro.params.insert("linha".to_string(), linha.into());
    erro
}

/// Erro de regra ligado à primeira linha com problema.
pub fn erro_na_linha(status: u16, code: &'static str, linha: i64) -> AppError {
    AppError::new(status, code).param("linha", linha)
}

fn lote_invalido(code: &'static str, erros: Vec<FieldError>) -> AppError {
    let linha = erros.first().and_then(|e| e.params.get("linha")).cloned();
    let mut erro = AppError::regra(code).param("linha", linha.unwrap_or_default());
    erro.fields = erros;
    erro
}

/// Data do consentimento legado: obrigatória e nunca futura (design D27).
fn consentimento(valor: Option<&str>, agora: DateTime<Utc>) -> Option<String> {
    let data = valor?.trim();
    (data_iso_valida(data) && *data <= *hoje_sao_paulo(agora)).then(|| format!("{data}T12:00:00Z"))
}

/// Sem nome de exibição, usa o primeiro nome.
fn nome_exibicao(informado: &str, completo: &str) -> String {
    if !informado.trim().is_empty() {
        return informado.to_string();
    }
    let completo = normalizar(completo);
    let primeiro = completo.split(' ').next().unwrap_or_default();
    let nome = if primeiro.chars().count() < 2 {
        completo.as_str()
    } else {
        primeiro
    };
    nome.chars().take(60).collect()
}

/// Valida o lote inteiro de membros, reunindo os erros por linha.
pub fn validar_membros(
    valores: &[Value],
    agora: DateTime<Utc>,
) -> Result<Vec<MembroImportado>, AppError> {
    let mut erros = Vec::new();
    let mut membros = Vec::new();
    for registro in registros::<RegistroMembro>(valores)? {
        let linha = registro.linha;
        let consentimento_em = consentimento(registro.consentimento_em.as_deref(), agora);
        if consentimento_em.is_none() {
            let erro = FieldError::new("consentimento_em", "ERR_CONSENTIMENTO_OBRIGATORIO");
            erros.push(erro_de_linha(erro, linha));
        }
        let entrada = MembroEntrada {
            nome_exibicao: nome_exibicao(&registro.nome_exibicao, &registro.nome_completo),
            nome_completo: registro.nome_completo,
            cpf: registro.cpf,
            telefone: registro.telefone,
            email: registro.email,
            data_batismo: registro.data_batismo,
            data_nascimento: None,
            perfil: None,
            vinculo: registro.vinculo,
        };
        match DadosMembro::validar(&entrada, Perfil::Membro, Vinculo::Membro, agora) {
            Ok(dados) => {
                if let Some(consentimento_em) = consentimento_em {
                    membros.push(MembroImportado {
                        linha,
                        dados,
                        consentimento_em,
                    });
                }
            }
            Err(e) => erros.extend(e.fields.into_iter().map(|f| erro_de_linha(f, linha))),
        }
    }
    if !erros.is_empty() {
        return Err(lote_invalido("ERR_LOTE_INVALIDO", erros));
    }
    let mut cpfs: Vec<&str> = Vec::new();
    for membro in &membros {
        if let Some(cpf) = membro.dados.cpf.as_deref() {
            if cpfs.contains(&cpf) {
                return Err(erro_na_linha(422, "ERR_CPF_REPETIDO_NO_LOTE", membro.linha));
            }
            cpfs.push(cpf);
        }
    }
    Ok(membros)
}

/// Valida o lote inteiro de saldos contra os fundos ativos da igreja.
pub fn validar_saldos(
    valores: &[Value],
    fundos: &[Fundo],
    agora: DateTime<Utc>,
) -> Result<Vec<SaldoImportado>, AppError> {
    let mut erros = Vec::new();
    let mut saldos: Vec<SaldoImportado> = Vec::new();
    for registro in registros::<RegistroSaldo>(valores)? {
        let linha = registro.linha;
        let mut invalido =
            |campo, codigo| erros.push(erro_de_linha(FieldError::new(campo, codigo), linha));
        let codigo = registro.fundo.trim();
        let fundo = fundos
            .iter()
            .find(|f| f.codigo.eq_ignore_ascii_case(codigo));
        if fundo.is_none() {
            invalido("fundo", "ERR_FUNDO_INVALIDO");
        }
        // A competência é obrigatória: saldo legado não assume o mês atual.
        let competencia = match registro.competencia.as_str() {
            "" => {
                invalido("competencia", "ERR_COMPETENCIA_INVALIDA");
                None
            }
            valor => MesFechadoPolicy::competencia(Some(valor), agora)
                .map_err(|e| {
                    e.fields
                        .iter()
                        .for_each(|f| invalido("competencia", f.code))
                })
                .ok(),
        };
        let valor = registro
            .valor_centavos
            .as_i64()
            .and_then(|v| MoneyCentavos::positivo(v).ok())
            .map(MoneyCentavos::get);
        if valor.is_none() {
            invalido("valor_centavos", "ERR_VALOR_INVALIDO");
        }
        let informada = normalizar(&registro.descricao);
        if !informada.is_empty() && !(3..=250).contains(&informada.chars().count()) {
            invalido("descricao", "ERR_DESCRICAO_INVALIDA");
        }
        if let (Some(fundo), Some(competencia), Some(valor_centavos)) = (fundo, competencia, valor)
        {
            let descricao = if informada.is_empty() {
                format!("Saldo inicial - {}", fundo.nome)
            } else {
                informada
            };
            saldos.push(SaldoImportado {
                linha,
                fundo_id: fundo.id.clone(),
                competencia,
                valor_centavos,
                descricao,
            });
        }
    }
    if !erros.is_empty() {
        return Err(lote_invalido("ERR_LOTE_INVALIDO", erros));
    }
    for (i, saldo) in saldos.iter().enumerate() {
        let repetido = saldos[..i]
            .iter()
            .any(|s| s.fundo_id == saldo.fundo_id && s.competencia == saldo.competencia);
        if repetido {
            return Err(erro_na_linha(409, "ERR_SALDO_JA_INFORMADO", saldo.linha));
        }
    }
    Ok(saldos)
}

//! Domínio financeiro: lançamentos imutáveis, fundos, compromissos, fechamento e repasse
//! missionário (PRD §6.2).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::shared::{AppError, Competencia, FieldError, MoneyCentavos, normalizar};

pub const MAX_COMPROVANTE_BYTES: u64 = 5 * 1024 * 1024;

/// Tipos aceitos de comprovante e a extensão da chave.
const TIPOS_COMPROVANTE: [(&str, &str); 3] = [
    ("application/pdf", "pdf"),
    ("image/jpeg", "jpg"),
    ("image/png", "png"),
];

pub fn extensao_do_comprovante(content_type: &str) -> Option<&'static str> {
    TIPOS_COMPROVANTE
        .iter()
        .find(|(tipo, _)| *tipo == content_type)
        .map(|(_, extensao)| *extensao)
}

/// Comprovantes de uma igreja ficam sob o mesmo prefixo.
pub fn prefixo_comprovantes(church_id: Uuid) -> String {
    format!("comprovantes/{church_id}/")
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UploadEntrada {
    #[serde(default)]
    pub content_type: String,
    #[serde(default)]
    pub tamanho_bytes: u64,
}

impl UploadEntrada {
    /// Devolve a extensão quando tipo e tamanho são aceitos.
    pub fn validar(&self) -> Result<&'static str, AppError> {
        let mut erros = Vec::new();
        let extensao = extensao_do_comprovante(&self.content_type);
        if extensao.is_none() {
            erros.push(FieldError::new("content_type", "ERR_COMPROVANTE_TIPO"));
        }
        if !(1..=MAX_COMPROVANTE_BYTES).contains(&self.tamanho_bytes) {
            erros.push(FieldError::new("tamanho_bytes", "ERR_COMPROVANTE_TAMANHO"));
        }
        match extensao {
            Some(extensao) if erros.is_empty() => Ok(extensao),
            _ => Err(AppError::validacao(erros)),
        }
    }
}

/// Regra de competência: a informada ou o mês atual em São Paulo, nunca futura (design D23).
/// O mês fechado é recusado pelo banco, na própria escrita.
pub struct MesFechadoPolicy;

impl MesFechadoPolicy {
    pub fn competencia(
        informada: Option<&str>,
        agora: DateTime<Utc>,
    ) -> Result<Competencia, AppError> {
        let erro = |codigo| AppError::validacao(vec![FieldError::new("competencia", codigo)]);
        let competencia = match informada.filter(|v| !v.is_empty()) {
            None => return Ok(Competencia::atual(agora)),
            Some(valor) => {
                Competencia::parse(valor).map_err(|_| erro("ERR_COMPETENCIA_INVALIDA"))?
            }
        };
        if competencia.futura(agora) {
            return Err(erro("ERR_COMPETENCIA_FUTURA"));
        }
        Ok(competencia)
    }
}

/// Repasse missionário de uma competência (PRD §6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ResumoMissoes {
    pub total_compromissos_centavos: i64,
    pub arrecadado_centavos: i64,
    pub complemento_caixa_geral_centavos: i64,
    pub saldo_fundo_missoes_centavos: i64,
}

pub struct CalculoMissoesService;

impl CalculoMissoesService {
    pub fn calcular(compromissos: i64, arrecadado: i64) -> ResumoMissoes {
        ResumoMissoes {
            total_compromissos_centavos: compromissos,
            arrecadado_centavos: arrecadado,
            complemento_caixa_geral_centavos: compromissos.saturating_sub(arrecadado).max(0),
            saldo_fundo_missoes_centavos: arrecadado.saturating_sub(compromissos).max(0),
        }
    }
}

/// Inteiro positivo em centavos; texto, fração ou zero são recusados.
fn valor_positivo(valor: &Value) -> Option<i64> {
    let centavos = valor.as_i64()?;
    MoneyCentavos::positivo(centavos)
        .ok()
        .map(MoneyCentavos::get)
}

/// Texto normalizado com o tamanho dentro dos limites da coluna.
fn texto(valor: &str, min: usize, max: usize) -> Option<String> {
    Some(normalizar(valor)).filter(|v| (min..=max).contains(&v.chars().count()))
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LancamentoEntrada {
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub fundo_id: String,
    #[serde(default)]
    pub categoria: String,
    #[serde(default)]
    pub descricao: String,
    #[serde(default)]
    pub valor_centavos: Value,
    pub competencia: Option<String>,
    /// Contribuinte, quando identificado.
    pub membro_id: Option<String>,
    pub comprovante_key: Option<String>,
    pub comprovante_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anexo {
    pub key: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosLancamento {
    pub tipo: &'static str,
    pub fundo_id: Uuid,
    pub categoria: String,
    pub descricao: String,
    pub valor_centavos: i64,
    pub competencia: Competencia,
    pub membro_id: Option<Uuid>,
    pub anexo: Option<Anexo>,
}

impl DadosLancamento {
    /// `ESTORNO` não é aceito aqui: ele nasce somente do estorno de um lançamento.
    pub fn validar(entrada: &LancamentoEntrada, agora: DateTime<Utc>) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let tipo = ["ENTRADA", "SAIDA"]
            .into_iter()
            .find(|t| *t == entrada.tipo);
        if tipo.is_none() {
            erros.push(FieldError::new("tipo", "ERR_TIPO_INVALIDO"));
        }
        let fundo_id = Uuid::try_parse(&entrada.fundo_id).ok();
        if fundo_id.is_none() {
            erros.push(FieldError::new("fundo_id", "ERR_FUNDO_INVALIDO"));
        }
        let categoria = texto(&entrada.categoria, 2, 60);
        if categoria.is_none() {
            erros.push(FieldError::new("categoria", "ERR_CATEGORIA_INVALIDA"));
        }
        let descricao = texto(&entrada.descricao, 3, 250);
        if descricao.is_none() {
            erros.push(FieldError::new("descricao", "ERR_DESCRICAO_INVALIDA"));
        }
        let valor = valor_positivo(&entrada.valor_centavos);
        if valor.is_none() {
            erros.push(FieldError::new("valor_centavos", "ERR_VALOR_INVALIDO"));
        }
        let competencia = MesFechadoPolicy::competencia(entrada.competencia.as_deref(), agora)
            .map_err(|e| erros.extend(e.fields))
            .ok();
        let membro = entrada.membro_id.as_deref().filter(|v| !v.is_empty());
        let membro_id = membro.and_then(|v| Uuid::try_parse(v).ok());
        if membro.is_some() && membro_id.is_none() {
            erros.push(FieldError::new("membro_id", "ERR_CONTRIBUINTE_INVALIDO"));
        }
        let anexo = match (&entrada.comprovante_key, &entrada.comprovante_sha256) {
            (None, None) => None,
            (Some(key), Some(sha256)) if sha256.len() == 64 => Some(Anexo {
                key: key.clone(),
                sha256: sha256.to_ascii_lowercase(),
            }),
            _ => {
                erros.push(FieldError::new("comprovante", "ERR_COMPROVANTE_INVALIDO"));
                None
            }
        };
        match (tipo, fundo_id, categoria, descricao, valor, competencia) {
            (
                Some(tipo),
                Some(fundo_id),
                Some(categoria),
                Some(descricao),
                Some(valor_centavos),
                Some(competencia),
            ) if erros.is_empty() => Ok(Self {
                tipo,
                fundo_id,
                categoria,
                descricao,
                valor_centavos,
                competencia,
                membro_id,
                anexo,
            }),
            _ => Err(AppError::validacao(erros)),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EstornoEntrada {
    #[serde(default)]
    pub justificativa: String,
    pub competencia: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosEstorno {
    pub justificativa: String,
    pub competencia: Competencia,
}

impl DadosEstorno {
    pub fn validar(entrada: &EstornoEntrada, agora: DateTime<Utc>) -> Result<Self, AppError> {
        let justificativa = texto(&entrada.justificativa, 3, 250).ok_or_else(|| {
            AppError::validacao(vec![FieldError::new(
                "justificativa",
                "ERR_JUSTIFICATIVA_OBRIGATORIA",
            )])
        })?;
        let competencia = MesFechadoPolicy::competencia(entrada.competencia.as_deref(), agora)?;
        Ok(Self {
            justificativa,
            competencia,
        })
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CompromissoEntrada {
    #[serde(default)]
    pub missionario_nome: String,
    #[serde(default)]
    pub campo_missionario: String,
    #[serde(default)]
    pub valor_mensal_centavos: Value,
    /// Omitido significa ativo.
    pub ativo: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosCompromisso {
    pub missionario_nome: String,
    pub campo_missionario: String,
    pub valor_mensal_centavos: i64,
    pub ativo: bool,
}

impl DadosCompromisso {
    pub fn validar(entrada: &CompromissoEntrada) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let nome = texto(&entrada.missionario_nome, 3, 100);
        if nome.is_none() {
            erros.push(FieldError::new(
                "missionario_nome",
                "ERR_MISSIONARIO_INVALIDO",
            ));
        }
        let campo = texto(&entrada.campo_missionario, 2, 100);
        if campo.is_none() {
            erros.push(FieldError::new("campo_missionario", "ERR_CAMPO_INVALIDO"));
        }
        let valor = valor_positivo(&entrada.valor_mensal_centavos);
        if valor.is_none() {
            erros.push(FieldError::new(
                "valor_mensal_centavos",
                "ERR_VALOR_INVALIDO",
            ));
        }
        match (nome, campo, valor) {
            (Some(missionario_nome), Some(campo_missionario), Some(valor_mensal_centavos)) => {
                Ok(Self {
                    missionario_nome,
                    campo_missionario,
                    valor_mensal_centavos,
                    ativo: entrada.ativo.unwrap_or(true),
                })
            }
            _ => Err(AppError::validacao(erros)),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConfirmacaoEntrada {
    /// Valor conferido no envelope; precisa ser o registrado na chamada.
    #[serde(default)]
    pub valor_centavos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fundo {
    pub id: String,
    pub codigo: String,
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lancamento {
    pub id: String,
    pub competencia: String,
    pub tipo: String,
    pub categoria: String,
    pub descricao: String,
    pub valor_centavos: i64,
    pub fundo_id: String,
    pub fundo_nome: String,
    pub membro_nome: Option<String>,
    pub autor_nome: String,
    pub created_at: String,
    /// Preenchidos somente no estorno.
    pub estorno_de: Option<String>,
    pub tipo_original: Option<String>,
    pub estornado: bool,
    pub tem_comprovante: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FiltroLancamentos {
    pub competencia: String,
    pub fundo_id: Option<String>,
    pub tipo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Compromisso {
    pub id: String,
    pub missionario_nome: String,
    pub campo_missionario: String,
    pub valor_mensal_centavos: i64,
    pub ativo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfertaPendente {
    pub id: String,
    pub classe: String,
    pub data_aula: String,
    pub valor_centavos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fechamento {
    pub competencia: String,
    /// Líquidas de estornos.
    pub total_entradas_centavos: i64,
    pub total_saidas_centavos: i64,
    pub repasse_missoes_total_centavos: i64,
    pub complemento_caixa_missoes_centavos: i64,
    pub fechado_por_nome: String,
    pub fechado_em: String,
}

/// Movimento de um fundo na competência. `estornos` já vem com o sinal aplicado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SaldoFundo {
    pub fundo_id: String,
    pub codigo: String,
    pub nome: String,
    pub saldo_anterior_centavos: i64,
    pub entradas_centavos: i64,
    pub saidas_centavos: i64,
    pub estornos_centavos: i64,
    pub saldo_final_centavos: i64,
}

/// Total líquido de estornos de uma categoria na competência.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TotalCategoria {
    pub tipo: String,
    pub categoria: String,
    pub valor_centavos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Balancete {
    pub competencia: String,
    /// Líquidas de estornos.
    pub entradas_centavos: i64,
    pub saidas_centavos: i64,
    pub saldo_anterior_centavos: i64,
    pub saldo_final_centavos: i64,
    pub fundos: Vec<SaldoFundo>,
    pub categorias: Vec<TotalCategoria>,
    pub missoes: ResumoMissoes,
    pub fechamento: Option<Fechamento>,
}

//! Domínio da EBD: classes, matrículas, chamada dominical com LWW por campo e contrato do
//! repositório.

use async_trait::async_trait;
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::shared::{
    AppError, FieldError, MoneyCentavos, data_iso_valida, hoje_sao_paulo, parse_utc,
};

/// Máximo de alunos numa chamada (payload de 64 KB).
pub const MAX_PRESENCAS: usize = 300;
const MAX_QUANTIDADE: i64 = 10_000;

/// Instante de LWW com milissegundos: `YYYY-MM-DDTHH:MM:SS.mmmZ` (design D73).
pub fn fmt_lww(instante: DateTime<Utc>) -> String {
    instante.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn normalizar(valor: &str) -> String {
    valor.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Entrada bruta de uma classe.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ClasseEntrada {
    #[serde(default)]
    pub nome: String,
    pub faixa_etaria: Option<String>,
    #[serde(default)]
    pub professor_id: String,
    /// Omitido no cadastro significa ativa.
    pub ativa: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosClasse {
    pub nome: String,
    pub faixa_etaria: Option<String>,
    pub professor_id: Uuid,
    pub ativa: bool,
}

impl DadosClasse {
    pub fn validar(entrada: &ClasseEntrada) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let nome = normalizar(&entrada.nome);
        if !(2..=80).contains(&nome.chars().count()) {
            erros.push(FieldError::new("nome", "ERR_CLASSE_NOME_INVALIDO"));
        }
        let faixa = normalizar(entrada.faixa_etaria.as_deref().unwrap_or_default());
        if faixa.chars().count() > 40 {
            erros.push(FieldError::new("faixa_etaria", "ERR_FAIXA_ETARIA_INVALIDA"));
        }
        let professor = Uuid::try_parse(&entrada.professor_id).ok();
        if professor.is_none() {
            erros.push(FieldError::new("professor_id", "ERR_PROFESSOR_INVALIDO"));
        }
        match professor {
            Some(professor_id) if erros.is_empty() => Ok(Self {
                nome,
                faixa_etaria: Some(faixa).filter(|f| !f.is_empty()),
                professor_id,
                ativa: entrada.ativa.unwrap_or(true),
            }),
            _ => Err(AppError::validacao(erros)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Classe {
    pub id: String,
    pub nome: String,
    pub faixa_etaria: Option<String>,
    pub professor_id: String,
    pub professor_nome: String,
    pub ativa: bool,
    pub total_alunos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Aluno {
    pub membro_id: String,
    pub nome: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClasseDetalhe {
    #[serde(flatten)]
    pub classe: Classe,
    pub alunos: Vec<Aluno>,
}

/// Campos numéricos da chamada, resolvidos um a um por LWW.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Campo {
    Visitantes,
    Biblias,
    Revistas,
    Oferta,
}

impl Campo {
    pub const ALL: [Campo; 4] = [
        Self::Visitantes,
        Self::Biblias,
        Self::Revistas,
        Self::Oferta,
    ];

    /// Nome da coluna de `ebd_chamadas` e valor de `ebd_chamada_campos.campo`.
    pub fn coluna(self) -> &'static str {
        match self {
            Self::Visitantes => "visitantes_qtd",
            Self::Biblias => "biblias_qtd",
            Self::Revistas => "revistas_qtd",
            Self::Oferta => "oferta_centavos",
        }
    }

    fn valido(self, valor: i64) -> bool {
        match self {
            Self::Oferta => MoneyCentavos::new(valor).is_ok(),
            _ => (0..=MAX_QUANTIDADE).contains(&valor),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ValorEntrada {
    pub valor: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PresencaEntrada {
    pub membro_id: String,
    pub presente: bool,
    pub updated_at: String,
}

/// Corpo do `PUT` da chamada. Campo numérico ausente não altera o gravado.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ChamadaEntrada {
    #[serde(default)]
    pub presencas: Vec<PresencaEntrada>,
    pub visitantes_qtd: Option<ValorEntrada>,
    pub biblias_qtd: Option<ValorEntrada>,
    pub revistas_qtd: Option<ValorEntrada>,
    pub oferta_centavos: Option<ValorEntrada>,
}

impl ChamadaEntrada {
    fn campo(&self, campo: Campo) -> Option<&ValorEntrada> {
        match campo {
            Campo::Visitantes => self.visitantes_qtd.as_ref(),
            Campo::Biblias => self.biblias_qtd.as_ref(),
            Campo::Revistas => self.revistas_qtd.as_ref(),
            Campo::Oferta => self.oferta_centavos.as_ref(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presenca {
    pub membro_id: Uuid,
    pub presente: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lancado {
    pub campo: Campo,
    pub valor: i64,
    pub updated_at: String,
}

/// Chamada validada, com os instantes já limitados ao relógio do servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosChamada {
    pub presencas: Vec<Presenca>,
    pub campos: Vec<Lancado>,
}

/// Instante canônico, nunca no futuro (design D16).
fn instante(valor: &str, agora: DateTime<Utc>) -> Option<String> {
    parse_utc(valor).map(|i| fmt_lww(i.min(agora)))
}

/// Data de aula: ISO válida e não futura em São Paulo (design D19).
pub fn validar_data(data: &str, agora: DateTime<Utc>) -> Result<(), AppError> {
    if !data_iso_valida(data) {
        return Err(AppError::regra("ERR_DATA_AULA_INVALIDA"));
    }
    if data > hoje_sao_paulo(agora).as_str() {
        return Err(AppError::regra("ERR_DATA_AULA_FUTURA"));
    }
    Ok(())
}

impl DadosChamada {
    pub fn validar(entrada: &ChamadaEntrada, agora: DateTime<Utc>) -> Result<Self, AppError> {
        if entrada.presencas.len() > MAX_PRESENCAS {
            return Err(AppError::payload_grande());
        }
        let mut erros = Vec::new();
        let mut presencas: Vec<Presenca> = Vec::with_capacity(entrada.presencas.len());
        for item in &entrada.presencas {
            let membro = Uuid::try_parse(&item.membro_id)
                .ok()
                .filter(|id| presencas.iter().all(|p| p.membro_id != *id));
            match (membro, instante(&item.updated_at, agora)) {
                (Some(membro_id), Some(updated_at)) => presencas.push(Presenca {
                    membro_id,
                    presente: item.presente,
                    updated_at,
                }),
                _ => erros.push(FieldError::new("presencas", "ERR_VALOR_INVALIDO")),
            }
        }
        let mut campos = Vec::new();
        for campo in Campo::ALL {
            let Some(item) = entrada.campo(campo) else {
                continue;
            };
            match instante(&item.updated_at, agora) {
                Some(updated_at) if campo.valido(item.valor) => campos.push(Lancado {
                    campo,
                    valor: item.valor,
                    updated_at,
                }),
                _ => erros.push(FieldError::new(campo.coluna(), "ERR_VALOR_INVALIDO")),
            }
        }
        if erros.is_empty() {
            Ok(Self { presencas, campos })
        } else {
            Err(AppError::validacao(erros))
        }
    }

    pub fn oferta(&self) -> Option<i64> {
        self.campos
            .iter()
            .find(|c| c.campo == Campo::Oferta)
            .map(|c| c.valor)
    }
}

/// Valor gravado e o instante da última alteração (`None`: nunca informado).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Marcado {
    pub valor: i64,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PresencaGravada {
    pub membro_id: String,
    pub presente: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Chamada {
    pub classe_id: String,
    pub data_aula: String,
    pub registrada: bool,
    pub visitantes_qtd: Marcado,
    pub biblias_qtd: Marcado,
    pub revistas_qtd: Marcado,
    pub oferta_centavos: Marcado,
    /// `PENDENTE` ou `CONFIRMADA`; ausente quando não há oferta.
    pub oferta_status: Option<String>,
    pub presencas: Vec<PresencaGravada>,
}

impl Chamada {
    /// Chamada ainda não registrada.
    pub fn vazia(classe_id: Uuid, data: &str) -> Self {
        Self {
            classe_id: classe_id.to_string(),
            data_aula: data.to_string(),
            ..Self::default()
        }
    }

    pub fn marcado(&mut self, campo: Campo) -> &mut Marcado {
        match campo {
            Campo::Visitantes => &mut self.visitantes_qtd,
            Campo::Biblias => &mut self.biblias_qtd,
            Campo::Revistas => &mut self.revistas_qtd,
            Campo::Oferta => &mut self.oferta_centavos,
        }
    }
}

/// Linha do histórico de chamadas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResumoChamada {
    pub data_aula: String,
    pub presentes: i64,
    pub total: i64,
    pub visitantes_qtd: i64,
    pub biblias_qtd: i64,
    pub revistas_qtd: i64,
    pub oferta_centavos: i64,
}

/// Turmas visíveis a quem consulta: todas ou somente as do professor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turmas {
    pub church_id: Uuid,
    pub professor: Option<Uuid>,
}

/// Identidade de uma gravação de chamada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gravacao<'a> {
    pub church_id: Uuid,
    pub classe_id: Uuid,
    pub data_aula: &'a str,
    pub autor: Uuid,
    pub agora: &'a str,
    pub chamada_id: Uuid,
    pub oferta_id: Uuid,
}

/// Quais chamadas carregar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Periodo<'a> {
    Data(Uuid, &'a str),
    Desde(&'a str),
}

#[async_trait(?Send)]
pub trait EbdRepository {
    /// `inativas` inclui as classes desativadas (somente quem gerencia).
    async fn classes(&self, turmas: Turmas, inativas: bool) -> Result<Vec<Classe>, AppError>;
    async fn classe(&self, turmas: Turmas, id: Uuid) -> Result<Option<ClasseDetalhe>, AppError>;
    /// `false`: o professor não é um membro ativo da igreja.
    async fn criar_classe(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosClasse,
        agora: &str,
    ) -> Result<bool, AppError>;
    async fn atualizar_classe(
        &self,
        church_id: Uuid,
        id: Uuid,
        dados: &DadosClasse,
        agora: &str,
    ) -> Result<bool, AppError>;
    async fn existe_classe(&self, church_id: Uuid, id: Uuid) -> Result<bool, AppError>;
    /// `false`: o aluno não é um membro ativo da igreja. Matrícula repetida é sucesso.
    async fn matricular(
        &self,
        church_id: Uuid,
        classe_id: Uuid,
        membro_id: Uuid,
        agora: &str,
    ) -> Result<bool, AppError>;
    async fn desmatricular(
        &self,
        church_id: Uuid,
        classe_id: Uuid,
        membro_id: Uuid,
    ) -> Result<(), AppError>;
    async fn alunos(&self, turmas: Turmas) -> Result<Vec<(String, Aluno)>, AppError>;
    async fn chamadas(
        &self,
        turmas: Turmas,
        periodo: Periodo<'_>,
    ) -> Result<Vec<Chamada>, AppError>;
    async fn historico(
        &self,
        church_id: Uuid,
        classe_id: Uuid,
        limite: i64,
        offset: i64,
    ) -> Result<(Vec<ResumoChamada>, i64), AppError>;
    /// Aplica a chamada por LWW e a oferta pendente numa única transação.
    async fn gravar(
        &self,
        gravacao: Gravacao<'_>,
        dados: &DadosChamada,
    ) -> Result<Chamada, AppError>;
}

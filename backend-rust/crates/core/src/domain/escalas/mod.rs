//! Domínio de escalas: cultos, itens, regra de conflito e vínculos de ministério.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::shared::{AppError, FieldError, data_iso_valida, horario_valido, normalizar};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CultoEntrada {
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub data_culto: String,
    #[serde(default)]
    pub horario_inicio: String,
    #[serde(default)]
    pub horario_fim: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosCulto {
    pub titulo: String,
    pub data_culto: String,
    pub horario_inicio: String,
    pub horario_fim: String,
}

impl DadosCulto {
    pub fn validar(entrada: &CultoEntrada) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let titulo = normalizar(&entrada.titulo);
        if !(3..=80).contains(&titulo.chars().count()) {
            erros.push(FieldError::new("titulo", "ERR_CULTO_TITULO_INVALIDO"));
        }
        if !data_iso_valida(&entrada.data_culto) {
            erros.push(FieldError::new("data_culto", "ERR_DATA_CULTO_INVALIDA"));
        }
        let inicio = horario_valido(&entrada.horario_inicio);
        if !inicio {
            erros.push(FieldError::new("horario_inicio", "ERR_HORARIO_INVALIDO"));
        }
        if !horario_valido(&entrada.horario_fim) {
            erros.push(FieldError::new("horario_fim", "ERR_HORARIO_INVALIDO"));
        } else if inicio && entrada.horario_fim <= entrada.horario_inicio {
            // Culto não cruza a meia-noite (design D20).
            erros.push(FieldError::new("horario_fim", "ERR_HORARIO_FIM_INVALIDO"));
        }
        if !erros.is_empty() {
            return Err(AppError::validacao(erros));
        }
        Ok(Self {
            titulo,
            data_culto: entrada.data_culto.clone(),
            horario_inicio: entrada.horario_inicio.clone(),
            horario_fim: entrada.horario_fim.clone(),
        })
    }
}

/// Nome de ministério ou função: 2 a 50 caracteres.
fn rotulo(valor: &str) -> Option<String> {
    Some(normalizar(valor)).filter(|v| (2..=50).contains(&v.chars().count()))
}

/// Nome de ministério informado no caminho dos vínculos.
pub fn validar_ministerio(valor: &str) -> Result<String, AppError> {
    rotulo(valor).ok_or_else(|| {
        AppError::validacao(vec![FieldError::new(
            "ministerio",
            "ERR_MINISTERIO_INVALIDO",
        )])
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ItemEntrada {
    #[serde(default)]
    pub ministerio: String,
    #[serde(default)]
    pub funcao: String,
    #[serde(default)]
    pub membro_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DadosItem {
    pub ministerio: String,
    pub funcao: String,
    pub membro_id: Uuid,
}

impl DadosItem {
    pub fn validar(entrada: &ItemEntrada) -> Result<Self, AppError> {
        let mut erros = Vec::new();
        let ministerio = rotulo(&entrada.ministerio);
        if ministerio.is_none() {
            erros.push(FieldError::new("ministerio", "ERR_MINISTERIO_INVALIDO"));
        }
        let funcao = rotulo(&entrada.funcao);
        if funcao.is_none() {
            erros.push(FieldError::new("funcao", "ERR_FUNCAO_INVALIDA"));
        }
        let membro = Uuid::try_parse(&entrada.membro_id).ok();
        if membro.is_none() {
            erros.push(FieldError::new("membro_id", "ERR_ESCALADO_INVALIDO"));
        }
        match (ministerio, funcao, membro) {
            (Some(ministerio), Some(funcao), Some(membro_id)) => Ok(Self {
                ministerio,
                funcao,
                membro_id,
            }),
            _ => Err(AppError::validacao(erros)),
        }
    }
}

/// Edição de um item. A troca de pessoa é a substituição, em rota própria.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AlteracaoEntrada {
    pub ministerio: Option<String>,
    pub funcao: Option<String>,
    pub confirmado: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    pub id: String,
    pub ministerio: String,
    pub funcao: String,
    pub membro_id: String,
    pub nome: String,
    pub confirmado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Culto {
    pub id: String,
    pub titulo: String,
    pub data_culto: String,
    pub horario_inicio: String,
    pub horario_fim: String,
    pub itens: Vec<Item>,
}

/// Mesma data e intervalos `[inicio, fim)` sobrepostos (design D20). As escritas aplicam a
/// mesma condição dentro do próprio SQL, para não haver corrida.
pub struct ConflitoEscalaPolicy;

impl ConflitoEscalaPolicy {
    pub fn sobrepoem(a: (&str, &str), b: (&str, &str)) -> bool {
        a.0 < b.1 && b.0 < a.1
    }

    /// 409 com o que o usuário precisa para resolver.
    pub fn erro(conflito: &Conflito) -> AppError {
        AppError::conflito("ERR_CONFLITO_ESCALA")
            .param("pessoa", conflito.pessoa.as_str())
            .param("culto", conflito.culto.as_str())
            .param("ministerio", conflito.ministerio.as_str())
            .param("horario_inicio", conflito.horario_inicio.as_str())
            .param("horario_fim", conflito.horario_fim.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflito {
    pub pessoa: String,
    pub culto: String,
    pub ministerio: String,
    pub horario_inicio: String,
    pub horario_fim: String,
}

/// Pessoa que pode ser escalada num culto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Candidato {
    pub membro_id: String,
    pub nome: String,
    /// Faz parte da equipe do ministério escolhido.
    pub equipe: bool,
    /// Ministério em que já está escalado num horário que se sobrepõe.
    pub ocupado: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vinculado {
    pub membro_id: String,
    pub nome: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Ministerio {
    pub nome: String,
    pub lideres: Vec<Vinculado>,
    pub membros: Vec<Vinculado>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Papel {
    Lider,
    Equipe,
}

impl Papel {
    /// Segmento do caminho: `lideres` ou `membros`.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "lideres" => Some(Self::Lider),
            "membros" => Some(Self::Equipe),
            _ => None,
        }
    }

    pub fn tabela(self) -> &'static str {
        match self {
            Self::Lider => "ministerio_lideres",
            Self::Equipe => "ministerio_membros",
        }
    }
}

/// Quais cultos carregar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filtro<'a> {
    Um(Uuid),
    Desde(&'a str),
    Antes(&'a str),
}

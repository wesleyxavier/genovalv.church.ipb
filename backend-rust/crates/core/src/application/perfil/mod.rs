//! Perfil próprio e família (spec `perfil-membro`).

use std::collections::BTreeMap;

use serde_json::Value;
use uuid::Uuid;

use super::AppState;
use crate::domain::membros::{
    Acesso, MembroCompleto, MembroRepository, Vinculos, data_nascimento_valida, telefone,
};
use crate::domain::shared::{AppError, FieldError, RequestContext, fmt_utc, normalizar};
use crate::infrastructure::sql::auditoria::AcaoAuditada;
use crate::infrastructure::sql::membros::SqlMembroRepository;
use crate::infrastructure::sql::perfil::{self as sql, DadosPerfil, DestinoFamilia, Familia};

/// Únicos campos que a própria pessoa pode enviar.
const CAMPOS_PROPRIOS: [&str; 3] = ["nome_completo", "telefone", "data_nascimento"];

fn repositorio(state: &AppState) -> SqlMembroRepository<'_> {
    SqlMembroRepository {
        db: state.db.as_ref(),
    }
}

pub struct ObterPerfilUseCase<'a> {
    pub state: &'a AppState,
}

impl ObterPerfilUseCase<'_> {
    /// O alvo é sempre o usuário da sessão. Audita o acesso a telefone e CPF.
    pub async fn executar(
        &self,
        ctx: &RequestContext,
    ) -> Result<(MembroCompleto, Vinculos), AppError> {
        let acesso = Acesso {
            id: self.state.ids.uuid_v7(),
            church_id: ctx.church_id,
            ator: ctx.user_id,
            alvo: ctx.user_id,
            trace_id: ctx.trace_id.clone(),
            em: fmt_utc(self.state.clock.now_utc()),
        };
        repositorio(self.state)
            .ficha_auditada(&acesso)
            .await?
            .ok_or_else(AppError::nao_encontrado)
    }
}

pub struct AtualizarPerfilUseCase<'a> {
    pub state: &'a AppState,
}

impl AtualizarPerfilUseCase<'_> {
    /// Qualquer campo fora da lista é recusado antes de gravar.
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        campos: &BTreeMap<String, Value>,
    ) -> Result<(), AppError> {
        if campos
            .keys()
            .any(|k| !CAMPOS_PROPRIOS.contains(&k.as_str()))
        {
            return Err(AppError::acesso_negado());
        }
        let agora = self.state.clock.now_utc();
        let texto = |campo: &str| {
            campos
                .get(campo)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
        };
        let mut erros = Vec::new();
        let nome_completo = normalizar(texto("nome_completo").unwrap_or_default());
        if !(3..=120).contains(&nome_completo.chars().count()) {
            erros.push(FieldError::new("nome_completo", "ERR_NOME_INVALIDO"));
        }
        let fone = texto("telefone").and_then(|v| {
            let fone = telefone(v);
            if fone.is_none() {
                erros.push(FieldError::new("telefone", "ERR_TELEFONE_INVALIDO"));
            }
            fone
        });
        let data_nascimento = texto("data_nascimento").map(str::to_string);
        if data_nascimento
            .as_deref()
            .is_some_and(|d| !data_nascimento_valida(d, agora))
        {
            erros.push(FieldError::new(
                "data_nascimento",
                "ERR_DATA_NASCIMENTO_INVALIDA",
            ));
        }
        if !erros.is_empty() {
            return Err(AppError::validacao(erros));
        }
        let dados = DadosPerfil {
            nome_completo,
            telefone: fone,
            data_nascimento,
        };
        let em = fmt_utc(agora);
        sql::atualizar(
            self.state.db.as_ref(),
            &dados,
            AcaoAuditada {
                id: self.state.ids.uuid_v7(),
                church_id: ctx.church_id,
                ator: ctx.user_id,
                acao: "perfil.editar",
                entidade: "membro",
                entidade_id: ctx.user_id,
                em: &em,
            },
        )
        .await
    }
}

pub async fn listar_familias(
    state: &AppState,
    ctx: &RequestContext,
) -> Result<Vec<Familia>, AppError> {
    sql::familias(state.db.as_ref(), ctx.church_id).await
}

/// Escolha recebida: criar uma família (`nova`), usar uma existente ou nenhuma.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FamiliaEntrada {
    pub familia_id: Option<String>,
    pub nova: Option<String>,
}

pub struct DefinirFamiliaUseCase<'a> {
    pub state: &'a AppState,
}

impl DefinirFamiliaUseCase<'_> {
    pub async fn executar(
        &self,
        ctx: &RequestContext,
        membro_id: Uuid,
        entrada: &FamiliaEntrada,
    ) -> Result<(), AppError> {
        let situacao = repositorio(self.state)
            .situacao(ctx.church_id, membro_id)
            .await?
            .ok_or_else(AppError::nao_encontrado)?;
        if situacao.anonimizado {
            return Err(AppError::conflito("ERR_MEMBRO_ANONIMIZADO"));
        }
        let destino = self.destino(ctx, entrada).await?;
        let em = fmt_utc(self.state.clock.now_utc());
        sql::definir_familia(
            self.state.db.as_ref(),
            &destino,
            AcaoAuditada {
                id: self.state.ids.uuid_v7(),
                church_id: ctx.church_id,
                ator: ctx.user_id,
                acao: "membro.familia",
                entidade: "membro",
                entidade_id: membro_id,
                em: &em,
            },
        )
        .await
    }

    async fn destino(
        &self,
        ctx: &RequestContext,
        entrada: &FamiliaEntrada,
    ) -> Result<DestinoFamilia, AppError> {
        let invalido = |campo, codigo| AppError::validacao(vec![FieldError::new(campo, codigo)]);
        if let Some(nome) = &entrada.nova {
            let nome = normalizar(nome);
            if !(2..=80).contains(&nome.chars().count()) {
                return Err(invalido("nova", "ERR_FAMILIA_NOME_INVALIDO"));
            }
            return Ok(DestinoFamilia::Nova {
                id: self.state.ids.uuid_v7(),
                nome,
            });
        }
        let Some(id) = entrada.familia_id.as_deref().filter(|v| !v.is_empty()) else {
            return Ok(DestinoFamilia::Nenhuma);
        };
        let recusa = || invalido("familia_id", "ERR_FAMILIA_INVALIDA");
        let id = Uuid::try_parse(id).map_err(|_| recusa())?;
        if !sql::familia_existe(self.state.db.as_ref(), ctx.church_id, id).await? {
            return Err(recusa());
        }
        Ok(DestinoFamilia::Existente(id))
    }
}

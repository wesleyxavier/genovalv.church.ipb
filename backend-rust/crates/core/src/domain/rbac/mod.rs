//! Matriz de permissões do PRD §5 com as decisões D2 e D6 do design.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Perfil {
    Admin,
    Secretaria,
    Tesouraria,
    ProfessorEBD,
    LiderCelula,
    LiderMinisterio,
    Membro,
}

impl Perfil {
    pub const ALL: [Perfil; 7] = [
        Self::Admin,
        Self::Secretaria,
        Self::Tesouraria,
        Self::ProfessorEBD,
        Self::LiderCelula,
        Self::LiderMinisterio,
        Self::Membro,
    ];

    /// Mesmo texto do `CHECK` de `membros.perfil`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::Secretaria => "Secretaria",
            Self::Tesouraria => "Tesouraria",
            Self::ProfessorEBD => "ProfessorEBD",
            Self::LiderCelula => "LiderCelula",
            Self::LiderMinisterio => "LiderMinisterio",
            Self::Membro => "Membro",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.as_str() == value)
    }
}

/// Alcance do acesso. O handler aplica o filtro correspondente na query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Escopo {
    Global,
    SuaTurma,
    SuaCelula,
    SuaEquipe,
    SeuMinisterio,
    Proprio,
    Negado,
}

macro_rules! matriz {
    ($($acao:ident => [$($e:ident),+];)+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
        pub enum Acao { $($acao),+ }

        impl Acao {
            pub const ALL: &'static [Acao] = &[$(Self::$acao),+];

            /// Colunas na ordem de `Perfil::ALL`.
            fn linha(self) -> [Escopo; 7] {
                use Escopo::*;
                match self { $(Self::$acao => [$($e),+]),+ }
            }
        }
    };
}

// Admin, Secretaria, Tesouraria, ProfessorEBD, LiderCelula, LiderMinisterio, Membro
matriz! {
    Sessao => [Proprio, Proprio, Proprio, Proprio, Proprio, Proprio, Proprio];
    ConviteCriar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    MembroListar => [Global, Global, Global, SuaTurma, SuaCelula, SuaEquipe, Proprio];
    MembroVerSensivel => [Global, Global, Proprio, Proprio, Proprio, Proprio, Proprio];
    MembroEditar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    MembroExportarLgpd => [Global, Global, Proprio, Proprio, Proprio, Proprio, Proprio];
    EbdConsultar => [Global, Global, Negado, SuaTurma, Negado, Negado, Negado];
    EbdGerenciar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    EbdRegistrarChamada => [Global, Global, Negado, SuaTurma, Negado, Negado, Negado];
    CelulaConsultar => [Global, Global, Negado, Negado, SuaCelula, Negado, Negado];
    CelulaGerenciar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    CelulaRegistrarReuniao => [Global, Global, Negado, Negado, SuaCelula, Negado, Negado];
    EscalaConsultar => [Global, Global, Global, Global, Global, Global, Global];
    EscalaGerenciar => [Global, Global, Negado, Negado, Negado, SeuMinisterio, Negado];
    CultoGerenciar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    VinculoGerenciar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    FinanceiroVerLancamentos => [Global, Negado, Global, Negado, Negado, Negado, Negado];
    FinanceiroLancar => [Global, Negado, Global, Negado, Negado, Negado, Negado];
    FinanceiroConfirmarOferta => [Global, Negado, Global, Negado, Negado, Negado, Negado];
    FinanceiroFecharMes => [Global, Negado, Global, Negado, Negado, Negado, Negado];
    FinanceiroVerBalancete => [Global, Global, Global, Negado, Negado, Negado, Negado];
    Importar => [Global, Global, Global, Negado, Negado, Negado, Negado];
    ImportarMembros => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    ImportarSaldos => [Global, Negado, Global, Negado, Negado, Negado, Negado];
    // Telas do design (change `telas-design`).
    PerfilProprio => [Proprio, Proprio, Proprio, Proprio, Proprio, Proprio, Proprio];
    FamiliaGerenciar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    ComunicadoConsultar => [Global, Global, Global, Global, Global, Global, Global];
    ComunicadoGerenciar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    EventoConsultar => [Global, Global, Global, Global, Global, Global, Global];
    EventoGerenciar => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    EventoInscrever => [Proprio, Proprio, Proprio, Proprio, Proprio, Proprio, Proprio];
    PainelAdministrativo => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    AniversarianteVer => [Global, Global, Negado, Negado, Negado, Negado, Negado];
    UsuarioGerenciar => [Global, Negado, Negado, Negado, Negado, Negado, Negado];
    AuditoriaVer => [Global, Negado, Negado, Negado, Negado, Negado, Negado];
    RelatorioVer => [Global, Global, Global, Negado, Negado, Negado, Negado];
    ConfiguracaoGerenciar => [Global, Negado, Negado, Negado, Negado, Negado, Negado];
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Permissao {
    pub acao: Acao,
    pub escopo: Escopo,
}

pub struct PermissaoPolicy;

impl PermissaoPolicy {
    pub fn escopo(perfil: Perfil, acao: Acao) -> Escopo {
        acao.linha()[perfil as usize]
    }

    /// Somente as ações permitidas, para o menu do frontend.
    pub fn permissoes(perfil: Perfil) -> Vec<Permissao> {
        Acao::ALL
            .iter()
            .map(|&acao| Permissao {
                acao,
                escopo: Self::escopo(perfil, acao),
            })
            .filter(|p| p.escopo != Escopo::Negado)
            .collect()
    }
}

//! Uma asserção por célula da matriz (PRD §5 + decisões D2 e D6).

use genova_core::domain::rbac::{Acao, Escopo, Perfil, PermissaoPolicy};

/// Colunas: Admin, Secretaria, Tesouraria, ProfessorEBD, LiderCelula, LiderMinisterio, Membro.
/// G=Global T=SuaTurma C=SuaCelula E=SuaEquipe M=SeuMinisterio P=Próprio -=Negado.
const ESPERADO: [(&str, &str); 37] = [
    ("Sessao", "PPPPPPP"),
    ("ConviteCriar", "GG-----"),
    ("MembroListar", "GGGTCEP"),
    ("MembroVerSensivel", "GGPPPPP"),
    ("MembroEditar", "GG-----"),
    ("MembroExportarLgpd", "GGPPPPP"),
    ("EbdConsultar", "GG-T---"),
    ("EbdGerenciar", "GG-----"),
    ("EbdRegistrarChamada", "GG-T---"),
    ("CelulaConsultar", "GG--C--"),
    ("CelulaGerenciar", "GG-----"),
    ("CelulaRegistrarReuniao", "GG--C--"),
    ("EscalaConsultar", "GGGGGGG"),
    ("EscalaGerenciar", "GG---M-"),
    ("CultoGerenciar", "GG-----"),
    ("VinculoGerenciar", "GG-----"),
    ("FinanceiroVerLancamentos", "G-G----"),
    ("FinanceiroLancar", "G-G----"),
    ("FinanceiroConfirmarOferta", "G-G----"),
    ("FinanceiroFecharMes", "G-G----"),
    ("FinanceiroVerBalancete", "GGG----"),
    ("Importar", "GGG----"),
    ("ImportarMembros", "GG-----"),
    ("ImportarSaldos", "G-G----"),
    ("PerfilProprio", "PPPPPPP"),
    ("FamiliaGerenciar", "GG-----"),
    ("ComunicadoConsultar", "GGGGGGG"),
    ("ComunicadoGerenciar", "GG-----"),
    ("EventoConsultar", "GGGGGGG"),
    ("EventoGerenciar", "GG-----"),
    ("EventoInscrever", "PPPPPPP"),
    ("PainelAdministrativo", "GG-----"),
    ("AniversarianteVer", "GG-----"),
    ("UsuarioGerenciar", "G------"),
    ("AuditoriaVer", "G------"),
    ("RelatorioVer", "GGG----"),
    ("ConfiguracaoGerenciar", "G------"),
];

fn codigo(escopo: Escopo) -> char {
    match escopo {
        Escopo::Global => 'G',
        Escopo::SuaTurma => 'T',
        Escopo::SuaCelula => 'C',
        Escopo::SuaEquipe => 'E',
        Escopo::SeuMinisterio => 'M',
        Escopo::Proprio => 'P',
        Escopo::Negado => '-',
    }
}

#[test]
fn matriz_completa() {
    assert_eq!(Acao::ALL.len(), ESPERADO.len());
    for (acao, (nome, linha)) in Acao::ALL.iter().zip(ESPERADO) {
        assert_eq!(serde_json::to_value(acao).expect("acao"), nome);
        for (perfil, esperado) in Perfil::ALL.into_iter().zip(linha.chars()) {
            let obtido = codigo(PermissaoPolicy::escopo(perfil, *acao));
            assert_eq!(obtido, esperado, "{nome} x {}", perfil.as_str());
        }
    }
}

#[test]
fn permissoes_omitem_negadas() {
    let membro = PermissaoPolicy::permissoes(Perfil::Membro);
    assert!(membro.iter().all(|p| p.escopo != Escopo::Negado));
    assert!(!membro.iter().any(|p| p.acao == Acao::FinanceiroLancar));
    assert_eq!(
        PermissaoPolicy::permissoes(Perfil::Admin).len(),
        Acao::ALL.len()
    );
}

#[test]
fn perfil_ida_e_volta() {
    for perfil in Perfil::ALL {
        assert_eq!(Perfil::parse(perfil.as_str()), Some(perfil));
        assert_eq!(
            serde_json::to_value(perfil).expect("perfil"),
            perfil.as_str()
        );
    }
    assert_eq!(Perfil::parse("root"), None);
}

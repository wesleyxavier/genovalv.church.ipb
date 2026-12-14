# PRD — Genova Church: telas do design

> **Tipo:** PRD de feature · **Versão:** 11.1.0 · **Data:** 2026-12-14 · **Status:** Aguardando aprovação
> **Base:** [PRD v11.0](../../11.0.0/prd/genova-church.md) (continua valendo)
> **Design:** [mockup A](../design/mockup-a-25-telas.png) · [mockup B](../design/mockup-b-18-telas.png)

## 1. Resumo
O design tem telas que o PRD v11.0 não pede. Este adendo inclui no escopo as telas não marcadas como "Futuro".

## 2. Escopo
- **Essencial:** telas de acesso, meu perfil e família, comunicados, eventos e inscrições, painel, aniversariantes, usuários, auditoria, relatórios, configurações.
- **Fora:** Patrimônio, Pastoral, Diaconia, Louvor avançado, Mídia, Inventário, pedidos de oração.

## 3. Regras
- O acesso não usa senha (PRD v11 §4.1): link por e-mail ou Google. Os campos de senha do design aparecem desabilitados. Confirmado pelo dono em 2026-12-14.
- Fase 7 continua fora: no ambiente local, o acesso usa `dev-auth` e o e-mail é simulado.
- Comunicados e eventos: Admin e Secretaria gerenciam; todos consultam os publicados.
- O membro edita o próprio nome, telefone e data de nascimento. O e-mail é a identidade de login e fica com a Secretaria. **A confirmar.**
- Inscrição em evento não tem controle de vagas.

## 4. Specs
`openspec/changes/telas-design/specs/`: acesso, perfil-membro, comunicados, eventos, painel, administracao.

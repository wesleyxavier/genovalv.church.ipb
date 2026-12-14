# Proposal: telas-design

- **PRD Ref:** `docs/11.1.0/prd/feature-telas-design.md`
- **PRD Check:** `[x]` Escopo dentro do PRD · `[x]` Respeita Fora do escopo e Regras Globais

## Why
O PR 1 não cobre várias telas do design: acesso, comunicados, eventos, painel, aniversariantes, administração.

## What Changes
- Telas de acesso sem senha, no visual do design.
- Meu perfil, edição dos próprios dados e família.
- Comunicados e eventos com inscrição.
- Painel do membro, painel administrativo e aniversariantes.
- Usuários e permissões, auditoria, relatórios e configurações.
- Migration `0004` aditiva.

## Out of Scope
- Telas "Futuro" do design (Patrimônio, Pastoral, Diaconia, Louvor avançado, Mídia, Inventário) e pedidos de oração.
- Fase 7 do PRD v11 (Auth0, SMTP, R2, deploy).

## Capabilities & Impact
- **Repos / Módulos afetados:** `backend-rust`, `frontend-vue`, `e2e`
- **New Capabilities:**
  - `acesso`: entrar, primeiro acesso, link de recuperação.
  - `perfil-membro`: meu perfil, edição própria, família.
  - `comunicados`: publicar e consultar avisos.
  - `eventos`: agenda, detalhe, inscrições.
  - `painel`: painéis e aniversariantes.
  - `administracao`: usuários, auditoria, relatórios, configurações.
- **Constraints:** `AGENTS.md`; build e testes em Docker; empilhada sobre `feature/mvp-gestao-eclesiastica` (PR 1).

## Success Criteria
- [ ] Toda tela não "Futuro" dos dois mockups tem rota ou desvio registrado em `design.md`.
- [ ] Os gates de `scripts/quality-gates.sh` passam.
- [ ] O PR traz screenshot desktop e mobile de cada tela nova.

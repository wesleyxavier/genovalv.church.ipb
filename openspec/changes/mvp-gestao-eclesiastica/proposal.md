# Proposal: mvp-gestao-eclesiastica

- **PRD Ref:** `docs/11.0.0/prd/genova-church.md` (Fases 1 a 6, §10.2; o PRD não numera specs)
- **PRD Check:** `[x]` Escopo dentro das Fases 1–6 · `[x]` Respeita Fase 7 isolada e regras globais (LGPD, RBAC, imutabilidade, i18n, WCAG 2.2 AA)

## Why
A igreja (~300 membros) precisa gerir membros, EBD, células, escalas e finanças em um único sistema acessível, com custo zero em nuvem. O repositório tem apenas o PRD; o MVP precisa rodar 100% local via Docker.

## What Changes
- Workspace Rust (`crates/core` puro + `crates/worker` wasm32) e SPA Vue 3 na mesma origem.
- `docker compose` com `sqld`, `app` (`wrangler dev`) e `tools` (profile separado para build e quality gates).
- Migrations `0001`/`0002` do PRD e `0003` aditiva (vínculos, LWW, importação, invariantes).
- `dev-auth`, sessão, chave IndexedDB, RBAC por escopo, idempotência e erros semânticos.
- Módulos: Membros & LGPD, EBD online + offline, Escalas, Células, Financeiro & Missões, Importação CSV/XLSX.
- Quality gates, E2E Playwright com `axe-core` e evidências em `docs/11.0.0/evidencias/`.

## Out of Scope
- Fase 7: Auth0 real, R2 real, SMTP, deploy Cloudflare/Turso, backup e `rclone` (somente ports e feature flag).
- Itens só do mockup: senha, comunicados, eventos/calendário, pastoral, famílias, notificações, gráfico financeiro.
- Traduções `en`/`es`; multi-tenancy ativa.

## Capabilities & Impact
- **Repos / Módulos afetados:** `backend-rust/`, `frontend-vue/`, `e2e/`, arquivos Docker na raiz, `docs/11.0.0/evidencias/`, `README.md`, `AGENTS.md`.
- **New Capabilities:**
  - `fundacao`: Docker, migrations, contratos HTTP, i18n, acessibilidade base.
  - `auth-rbac`: `dev-auth`, sessão, chave offline, matriz de permissões.
  - `membros-lgpd`: cadastro, máscara, auditoria, anonimização, exportação, retenção.
  - `ebd`: classes, matrículas, chamada online/offline, folha A4, oferta pendente.
  - `escalas`: cultos, escalas, conflito, substituição, leitura offline.
  - `celulas`: células, participantes, reuniões semanais.
  - `financeiro`: lançamentos imutáveis, estornos, fundos, missões, fechamento, anexos, balancete.
  - `importacao`: parse no navegador, preview, lotes atômicos idempotentes.
- **Modified Capabilities:** nenhuma.
- **Constraints:** `AGENTS.md`; repositório público (somente dados fictícios); zero PII em logs; Rust e Node somente em containers; push/PR somente com autorização do usuário.

## Success Criteria
- [ ] Todos os comandos do PRD §10.2 terminam com saída `0` dentro dos containers.
- [ ] `core` com 100% de linhas; ViewModels, Use Cases e Helpers do frontend com 100%.
- [ ] E2E cobre todos os módulos, troca de perfil, fluxo offline da EBD e zero violações `axe-core` WCAG 2.2 AA.
- [ ] Cada módulo tem screenshots desktop e mobile com dados fictícios em `docs/11.0.0/evidencias/`.

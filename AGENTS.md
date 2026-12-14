# Genova Church — Instruções para Agentes de IA

> Documentação para humanos: [README.md](README.md).

## Propósito
Sistema de Gestão Eclesiástica (~300 membros). PRD vigente: [docs/11.0.0/prd/genova-church.md](docs/11.0.0/prd/genova-church.md). Referência visual: [mockup](docs/11.0.0/design/mockup-telas.webp). `docs/1.0.0/` é histórico.

## Stack
`backend-rust/` (workspace Rust: `core` puro + `worker` wasm32), `frontend-vue/` (Vue 3, TypeScript, Tailwind, vue-i18n), libSQL (`sqld` local, Turso em produção).

## Comandos
| Ação | Comando |
| ---- | ------- |
| Executar | `docker compose up -d --build` |
| Quality gates | PRD §10.2 |

## Regras de operação
1. **Regra Zero:** nunca presuma. Requisito ambíguo vira pergunta curta ao usuário.
2. **Autorização:** nunca `commit`, `push` ou criar PR sem autorização explícita do usuário.
3. **Nunca sobrescreva** arquivo existente sem perguntar.
4. **graphify:** com `graphify-out/graph.json` presente, consulte `graphify query "<pergunta>"` antes de varrer arquivos.

## Fluxo de especificação
OpenSpec com schema `genova-flow` (`openspec/schemas/genova-flow/`).

## Convenções
- Docs versionados: PRD em `docs/<versão>/prd/`, design em `docs/<versão>/design/`.
- Código em inglês ou nos nomes de domínio do PRD; interface em PT-BR via `vue-i18n`.
- Branch base de feature: `develop`.

## Restrições
- Repositório **público**: nunca commitar dado real de membro nem segredo.
- Zero PII em logs. Autorização sempre no backend.

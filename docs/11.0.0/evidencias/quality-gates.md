# Quality gates

- **Data:** 2026-12-14
- **Comando:** `bash scripts/quality-gates.sh`
- **Resultado:** código de saída `0`, "TODOS OS GATES PASSARAM em 289s" (caches de build quentes, volumes de dados recriados).
- **Ambiente:** Docker; `rustc` 1.100.1, Node 22.23.5, Playwright 1.66.0.
- **`sqld`:** `ghcr.io/tursodatabase/libsql-server@sha256:6dd3eb276d9d3604e4a48ac4a999a2e267814732d57d7e94c04ba71482333a67`

## Gates

| # | Gate | Comando | Saída resumida | Código |
| --- | --- | --- | --- | --- |
| 1 | Ambiente limpo | `docker compose down` e remoção dos volumes de dados | volumes recriados | 0 |
| 2 | Compose saudável e migrations | `docker compose up -d --build --wait` | `sqld` e `app` healthy | 0 |
| 3 | Formatação | `cargo fmt --all --check` | sem diferenças | 0 |
| 4 | Clippy nativo | `cargo clippy --workspace --all-targets -- -D warnings` | sem avisos | 0 |
| 5 | Clippy wasm32 | `genova-worker` sem features, `dev-auth` e `prod-cloud` | sem avisos | 0 |
| 6 | Cobertura do core | `cargo llvm-cov -p core --fail-under-lines 100` | 119 testes; linhas 5998/5998 (100%); funções 939/939 (100%); regiões 93,85% (sem meta) | 0 |
| 7 | Integração do worker | `cargo test -p genova-worker --test '*'` | 32 testes, 0 falhas, contra `sqld` real | 0 |
| 8 | Dependências do frontend | `npm ci && npm audit` | 0 vulnerabilidades | 0 |
| 9 | Type-check | `npm run type-check` | sem erros | 0 |
| 10 | Lint | `npm run lint` | sem avisos | 0 |
| 11 | Testes do frontend | `npm run test:unit -- --coverage` | 13 arquivos, 190 testes; 100% em statements, branches, funções e linhas do escopo medido (ViewModels, Use Cases, Helpers) | 0 |
| 12 | Seed | `node scripts/seed-demo.mjs` | dados fictícios | 0 |
| 13 | E2E | `npm ci && npm audit && npx playwright test` | 121 passaram, 1 ignorado (gaveta do celular no projeto desktop); `axe-core` sem violações; 0 vulnerabilidades | 0 |
| 14 | Dados finais | `node ../scripts/reset-db.mjs` | banco com o seed de demonstração | 0 |

## Falhas encontradas antes da execução verde

Execução com `--do-zero` (`docker compose down -v`, sem caches) e execuções anteriores:

1. `cargo fmt` falhou nos arquivos da revisão. Corrigido com `cargo fmt --all`.
2. O E2E de compromisso missionário falhou em desktop e celular. O nome de teste era prefixo de um nome do seed. Nome trocado.

## Fora dos gates

- Leitor de tela real (NVDA, VoiceOver, TalkBack): não testado.
- Limites de CPU do Cloudflare Workers gratuito: não medidos.
- Fase 7 (Auth0, R2, SMTP, deploy, backup): não implementada.

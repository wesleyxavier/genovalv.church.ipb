# Quality gates

- **Data:** 2026-12-14
- **Comando:** `bash scripts/quality-gates.sh`
- **Resultado:** código de saída `0`, "TODOS OS GATES PASSARAM em 434s" (caches de build quentes, volumes de dados recriados).
- **Ambiente:** Docker, projeto compose `genova-church-mvp`; `rustc` 1.100.1, Node 22.23.5, Playwright 1.66.0.
- **`sqld`:** `ghcr.io/tursodatabase/libsql-server@sha256:6dd3eb276d9d3604e4a48ac4a999a2e267814732d57d7e94c04ba71482333a67`

## Gates

| # | Gate | Comando | Saída resumida | Código |
| --- | --- | --- | --- | --- |
| 1 | Ambiente limpo | `docker compose down` e remoção dos volumes de dados | volumes recriados | 0 |
| 2 | Compose saudável e migrations | `docker compose up -d --build --wait` | `sqld` e `app` healthy | 0 |
| 3 | Formatação | `cargo fmt --all --check` | sem diferenças | 0 |
| 4 | Clippy nativo | `cargo clippy --workspace --all-targets -- -D warnings` | sem avisos | 0 |
| 5 | Clippy wasm32 | `genova-worker` sem features, `dev-auth` e `prod-cloud` | sem avisos | 0 |
| 6 | Cobertura do core | `cargo llvm-cov -p core --fail-under-lines 100` | 159 testes; linhas 8645/8645 (100%); funções 1307/1307 (100%); regiões 93,98% (sem meta) | 0 |
| 7 | Integração do worker | `cargo test -p genova-worker --test '*'` | 40 testes, 0 falhas, contra `sqld` real | 0 |
| 8 | Dependências do frontend | `npm ci && npm audit` | 0 vulnerabilidades | 0 |
| 9 | Type-check | `npm run type-check` | sem erros | 0 |
| 10 | Lint | `npm run lint` | sem avisos | 0 |
| 11 | Testes do frontend | `npm run test:unit -- --coverage` | 18 arquivos, 239 testes; 100% em statements, branches, funções e linhas do escopo medido (ViewModels, Use Cases, Helpers) | 0 |
| 12 | Seed | `node scripts/seed-demo.mjs` | dados fictícios | 0 |
| 13 | E2E | `npm ci && npm audit && npx playwright test` | 165 passaram, 1 ignorado (gaveta do celular no projeto desktop); `axe-core` sem violações; 0 vulnerabilidades | 0 |
| 14 | Dados finais | `node ../scripts/reset-db.mjs` | banco com o seed de demonstração | 0 |

## Falhas encontradas antes da execução verde

1. Dois testes de E2E do menu do perfil Administrador falharam (desktop e celular). "Importação" e "Usuários" tinham a mesma ordem (70). "Usuários" passou para 71.
2. O teste de importação em lotes falhou uma vez no desktop. O Service Worker assumiu a página e a requisição escapou do `page.route`. O teste passou a bloquear o Service Worker.
3. A revisão das capturas mostrou que o menu lateral do Administrador não cabia em 800 px de altura. O espaço entre itens diminuiu e o menu passou a rolar.

## Fora dos gates

- Leitor de tela real (NVDA, VoiceOver, TalkBack): não testado.
- Limites de CPU do Cloudflare Workers gratuito: não medidos.
- Auth0, R2, SMTP, deploy e backup: não implementados.

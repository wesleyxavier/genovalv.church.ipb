# Tasks: mvp-gestao-eclesiastica

> Regras inegociáveis:
> 1) Trabalhar, testar e commitar EXCLUSIVAMENTE em `worktrees/feature/mvp-gestao-eclesiastica/`.
> 2) Subagent: `git commit` local por grupo. PROIBIDO `git push` ou PR sem autorização do usuário.
> 3) Rust e Node somente em containers: `docker compose --profile tools run --rm tools <comando>`.
> 4) Antes de codar, ler `design.md` (contratos e Decisões assumidas) e a spec da capability. Não alterar `0001`/`0002` após a Fase 1.
> 5) Executar os grupos em ordem. Cada fase entrega backend, frontend e testes, com `core` em 100% de linhas e ViewModels/Use Cases/Helpers em 100%.
> 6) Somente dados fictícios. Nenhum segredo no repositório. Nunca `--no-verify`.

## 0. Branch
- [x] 0.1 Worktree `worktrees/feature/mvp-gestao-eclesiastica` criado a partir de `develop`
- [x] 0.1b Artefatos da change gerados dentro do worktree
- [x] 0.2 Preparação do worktree concluída antes do propose

## 1. Fase 1 - Fundação (specs `fundacao`, `auth-rbac`)
- [x] 1.1 Criar `Dockerfile.tools`, service `tools` (profile, `network_mode: service:app`, volumes nomeados) e `.gitattributes`
- [x] 1.2 Criar workspace Rust (`core` com lib `genova_core`, `worker`), features `dev-auth` e `prod-cloud`, `wrangler.toml`; fixar versões e `Cargo.lock`
- [x] 1.3 Criar migrations `0001` (literal do PRD), `0002` (índices e seed), `0003` (design.md) e `migrate.mjs`
- [x] 1.4 Domain shared: `AppError`, ValueObjects (`Cpf`, `Email`, `MoneyCentavos`, `UuidV7`, competência São Paulo), `RequestContext`; todos os ports e fakes
- [x] 1.5 RBAC: `Perfil`, `Acao`, `Escopo`, `PermissaoPolicy` com a matriz completa e teste por célula da matriz
- [x] 1.6 Codec Hrana, `HranaDb` (`query`, `batch`, `transaction`) e transports `fetch` e nativo
- [x] 1.7 Router, pipeline de middlewares (trava dev, auth, Origin, payload, RBAC, idempotência, headers, log) e módulos com `register()` vazio
- [x] 1.8 Auth: `DevAuthGuard`, `SessionAuthGuard`, `me`, `logout`, `dev-usuarios`, preservação de chave, convites (fakes, 501 sem `prod-cloud`)
- [x] 1.9 `FileStoragePort`, `LocalDiskStorageAdapter` com rota local assinada (D26); stub R2 sob `prod-cloud`
- [x] 1.10 `#[event(scheduled)]` e rotina diária (idempotência e sessões expiradas)
- [x] 1.11 Frontend: Vite, Vue 3, TypeScript, Tailwind com tokens, `vue-i18n`, module registry, `apiClient`, AppShell responsivo, tela de acesso dev, Início, acesso negado
- [x] 1.12 Componentes e composables acessíveis base, tema Alto Contraste, CSP em `_headers`
- [x] 1.13 PWA (app shell), `indexeddb_cipher.ts`, `outbox_queue.ts` genérica e bloqueio de logout
- [x] 1.14 `Dockerfile.dev`, `docker-compose.yml` (portas configuráveis, healthcheck verificado na imagem `sqld`), entrypoint e `seed-demo.mjs`
- [x] 1.15a Testes backend: unitários `core` (100% de linhas) e integração (`STRICT`, `CHECK`, rollback, idempotência, migrations reexecutadas, `church_id`)
- [x] 1.15b Testes Vitest (depende do frontend, tasks 1.11 a 1.13)
- [x] 1.16 Playwright base (projetos desktop e mobile, fixture de perfil, helpers `axe` e screenshot), `e2e/specs/fundacao.spec.ts` e evidências `fundacao-*`
- [x] 1.17 Verificar `docker compose up -d --build` saudável, clippy, type-check e cobertura
- [x] 1.18 Commit local `feat(fundacao): ...` (sem push)

## 2. Fase 2 - Membros e LGPD (spec `membros-lgpd`)
- [x] 2.1 Domain `Membro`, `TermoConsentimento`, repository trait e SQL com filtro de escopo
- [x] 2.2 Use cases: cadastrar, atualizar, pesquisar, detalhar com auditoria atômica, inativar e reativar
- [x] 2.3 Use cases: anonimizar, exportar LGPD, anonimização por retenção na rotina diária
- [x] 2.4 Rotas, DTOs por perfil e proteção de perfil (D3)
- [x] 2.5 Frontend: lista, ficha com abas, formulário, confirmação de anonimização, exportação imprimível
- [x] 2.6 Testes unitários, integração (auditoria, RBAC/escopo, CPF duplicado) e Vitest 100%
- [x] 2.7 E2E `membros.spec.ts` com `axe` e screenshots `membros-*` desktop e mobile
- [x] 2.8 Commit local `feat(membros): ...` (sem push)

## 3. Fase 3 - EBD online e offline (spec `ebd`)
- [x] 3.1 Domain e SQL de classes, matrículas, chamada com LWW por campo e oferta pendente
- [x] 3.2 Use cases e rotas, incluindo `offline-pacote` e `Idempotency-Key` obrigatória
- [x] 3.3 Frontend: cards de classes, matrículas, chamada, estado offline, itens falhos, folha A4
- [x] 3.4 Integrar chamada com cache cifrado e Outbox; sincronizar no evento `online`
- [x] 3.5 Testes unitários, integração (LWW, transação, oferta confirmada) e Vitest 100%
- [x] 3.6 E2E `ebd.spec.ts`: offline e sync sem duplicar, F5 offline, logout bloqueado, IndexedDB sem texto claro, `axe`, screenshots `ebd-*`
- [x] 3.7 Commit local `feat(ebd): ...` (sem push)

## 4. Fase 4 - Escalas e Células (specs `escalas`, `celulas`)
- [x] 4.1 Domain `Culto`, `EscalaItem`, `ConflitoEscalaPolicy`, SQL com inserção condicional e vínculos de ministério
- [x] 4.2 Use cases e rotas de cultos, escalas, substituição, confirmação e `offline-pacote`
- [x] 4.3 Domain, SQL, use cases e rotas de células, participantes e reuniões
- [x] 4.4 Frontend escalas: lista, edição, substituição, vínculos, cache offline somente leitura, impressão
- [x] 4.5 Frontend células: lista, formulário, participantes, reuniões
- [x] 4.6 Testes unitários, integração (sobreposição, concorrência, escopo) e Vitest 100%
- [x] 4.7 E2E `escalas.spec.ts` e `celulas.spec.ts` com `axe` e screenshots `escalas-*`, `celulas-*`
- [x] 4.8 Commit local `feat(escalas,celulas): ...` (sem push)

## 5. Fase 5 - Financeiro, Missões e Anexos (spec `financeiro`)
- [x] 5.1 Domain `Fundo`, `LancamentoFinanceiro`, `FechamentoMensal`, `CompromissoMissionario`, `MesFechadoPolicy`, `CalculoMissoesService`
- [x] 5.2 SQL e use cases: lançar, estornar, listar, compromissos, fechar mês com totais calculados em SQL
- [x] 5.3 `ConfirmarOfertaEbdUseCase` (atômico), `GerarUrlUploadComprovanteUseCase` e download assinado
- [x] 5.4 Limpeza de arquivos órfãos na rotina diária
- [x] 5.5 Frontend: resumo, lançamentos, estorno, upload, ofertas pendentes, compromissos, fechamento, balancete imprimível, bloqueio offline
- [x] 5.6 Testes unitários, integração (triggers, mês fechado, estorno único, oferta dupla, URL expirada) e Vitest 100%
- [x] 5.7 E2E `financeiro.spec.ts` com `axe` e screenshots `financeiro-*`
- [x] 5.8 Commit local `feat(financeiro): ...` (sem push)

## 6. Fase 6 - Importação de legado (spec `importacao`)
- [x] 6.1 Domain e `ImportarLoteLegadoUseCase` (membros e saldos), reutilizando regras das Fases 2 e 5
- [x] 6.2 SQL atômico com `importacao_lotes`, deduplicação por CPF e rota com RBAC por tipo
- [x] 6.3 `importacao.worker.ts` (`papaparse`, `read-excel-file`) sob demanda e modelos CSV fictícios
- [x] 6.4 Frontend: stepper Arquivo, Conferência, Concluir, com progresso anunciado e retomada
- [x] 6.5 Testes unitários, integração (atomicidade, reenvio, saldo duplicado) e Vitest 100%
- [x] 6.6 E2E `importacao.spec.ts` (CSV e XLSX) com `axe` e screenshots `importacao-*`
- [x] 6.7 Commit local `feat(importacao): ...` (sem push)

## 7. Quality gates, E2E e evidências
- [x] 7.1 `scripts/quality-gates.sh`: migrations, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo llvm-cov -p core --fail-under-lines 100`, `cargo test -p worker --test '*'`
- [x] 7.2 No mesmo script: `npm --prefix frontend-vue run type-check` e `npm --prefix frontend-vue run test:unit -- --coverage`
- [x] 7.3 Ambiente do zero (`docker compose down -v` somente deste projeto), `up -d --build`, app saudável, `seed-demo`
- [x] 7.4 `npx playwright test`: todos os módulos, troca de perfis RBAC, offline da EBD, `axe` sem violações
- [x] 7.5 Gravar `docs/11.0.0/evidencias/quality-gates.md` (comando, saída resumida, código de saída, digest do `sqld`)
- [x] 7.6 Abrir os screenshots de cada módulo, conferir contra o mockup e confirmar ausência de dados reais
- [x] 7.7 Commit local `test: quality gates e evidencias` (sem push)

## 8. Pre-PR
- [x] 8.1 Atualizar `README.md` (execução, portas, perfis dev, gates) e `AGENTS.md` (comandos)
- [x] 8.2 Registrar decisões e achados no `memorygraph` (tag `project:genovalv.church.ipb`)
- [x] 8.3 `git fetch` e `git merge origin/develop`; resolver conflitos e reexecutar os gates
- [ ] 8.4 Atualizar `Status: Implementada` no PRD somente se todas as specs passarem — não aplicado: o PRD inclui a Fase 7, não implementada
- [x] 8.5 Executar `graphify update .` e revisar o diff em busca de segredos ou PII
- [x] 8.6 Commit local `docs: pre-pr` (sem push)

## 9. Create PR
- [ ] 9.1 Perguntar ao usuário se pode fazer `git push` e criar o PR (`feature/mvp-gestao-eclesiastica` -> `develop`)
- [ ] 9.2 Somente após confirmação explícita: `git push` e PR via MCP GitHub

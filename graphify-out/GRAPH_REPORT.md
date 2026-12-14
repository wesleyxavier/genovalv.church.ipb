# Graph Report - mvp-gestao-eclesiastica  (2026-12-14)

## Corpus Check
- 221 files · ~97,279 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1531 nodes · 2747 edges · 120 communities (117 shown, 3 thin omitted)
- Extraction: 99% EXTRACTED · 1% INFERRED · 0% AMBIGUOUS · INFERRED: 37 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2fabbcc6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)
- genova-church-proposta-original.md
- PRD — Genova Church
- 11. Módulos futuros
- Tasks: [Change Name]
- 6.2. Funcionalidades
- Genova Church — Instruções para Agentes de IA
- 5. Módulo de autenticação e usuários
- Delta Spec: [Capability Name]
- 15. Fases de desenvolvimento
- Proposal: [Change Name]
- 12. Requisitos não funcionais
- Design: [Change Name]
- 10. Administração e permissões
- 13. Arquitetura proposta
- 7. Portal do membro
- 9. Módulo Events — Agenda e eventos
- 3. Escopo do produto
- 4. Identidade visual e experiência
- ADDED Requirements
- ADDED Requirements
- Contracts & Data Model
- ADDED Requirements
- ADDED Requirements
- Requirement: Sessão e chave offline
- Requirement: Lotes atômicos e idempotentes
- Requirement: Gestão de células
- Tasks: mvp-gestao-eclesiastica
- Proposal: mvp-gestao-eclesiastica
- 14. Estrutura de telas
- 1. Visão do produto
- 8. Módulo Notices — Comunicados
- mod.rs
- AppState
- StorageError
- Stmt
- Router
- AppError
- mod.rs
- domain.rs
- UuidV7Gen
- auth.rs
- lib.rs
- pipeline.rs
- hrana.mjs
- dto.rs
- package.json
- app-entrypoint.sh
- devDependencies
- useAcesso.viewmodel.ts
- hrana.rs
- sessao.rs
- value_objects.rs
- compilerOptions
- Router
- AppShell.vue
- session.ts
- Inicio.page.vue
- helpers.spec.ts
- components.spec.ts
- HttpRequest
- main.ts
- AppIcon.vue
- Bloqueado.page.vue
- module.ts
- RequestContext
- routes.rs
- carregar-sessao.ts
- Perfil
- App
- local_storage.rs
- test.ts
- package.json
- Drawer.vue
- executar
- auth_it.rs
- App.vue
- sair.ts
- Tabs.vue
- .header
- mod.rs

## God Nodes (most connected - your core abstractions)
1. `AppError` - 54 edges
2. `AppState` - 40 edges
3. `HttpRequest` - 35 edges
4. `Router` - 33 edges
5. `Stmt` - 32 edges
6. `DbError` - 27 edges
7. `StorageError` - 27 edges
8. `HttpResponse` - 23 edges
9. `LocalDiskStorageAdapter` - 19 edges
10. `Route` - 19 edges

## Surprising Connections (you probably didn't know these)
- `Permissao` --references--> `Acao`  [EXTRACTED]
  backend-rust/crates/core/src/domain/rbac/mod.rs → frontend-vue/src/shared/session/session.ts
- `tabela_de_rotas_da_fundacao()` --calls--> `rotas()`  [INFERRED]
  backend-rust/crates/core/tests/suite/pipeline.rs → backend-rust/crates/core/src/presentation/app.rs
- `session_auth()` --calls--> `hash_token()`  [INFERRED]
  backend-rust/crates/core/src/application/auth/guard.rs → backend-rust/crates/core/src/application/auth/sessao.rs
- `session_auth()` --calls--> `fmt_utc()`  [INFERRED]
  backend-rust/crates/core/src/application/auth/guard.rs → backend-rust/crates/core/src/domain/shared/tempo.rs
- `session_auth()` --calls--> `parse_utc()`  [INFERRED]
  backend-rust/crates/core/src/application/auth/guard.rs → backend-rust/crates/core/src/domain/shared/tempo.rs

## Import Cycles
- 1-file cycle: `backend-rust/crates/core/tests/suite/rbac.rs -> backend-rust/crates/core/tests/suite/rbac.rs`

## Communities (120 total, 3 thin omitted)

### Community 0 - "PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)"
Cohesion: 0.13
Nodes (9): HttpResponse, Paginacao, Result, Self, String, T, Value, Vec (+1 more)

### Community 1 - "genova-church-proposta-original.md"
Cohesion: 0.25
Nodes (7): 16. Estratégia de testes, 17. Indicadores de sucesso do MVP, 18. Decisões e pendências, 19. Definição final do MVP, 2. Público e atores, PRD — Genova Church, Sistema de Gestão e Relacionamento da Igreja

### Community 2 - "PRD — Genova Church"
Cohesion: 0.05
Nodes (39): Comandos, Convenções, Fluxo de especificação, Genova Church — Instruções para Agentes de IA, Propósito, Regras de operação, Restrições, Stack (+31 more)

### Community 3 - "11. Módulos futuros"
Cohesion: 0.20
Nodes (10): 11.1. Sunday School — EBD, 11.2. Finance — Financeiro, 11.3. Cell Groups — Células, 11.4. Pastoral, 11.5. Diaconia, 11.6. Worship — Louvor, 11.7. Media — Mídia, 11.8. Inventory — Patrimônio (+2 more)

### Community 4 - "Tasks: [Change Name]"
Cohesion: 0.20
Nodes (9): 0. Branch, 1.3 Commit Grupo 1, 1. [Nome do Grupo 1], 2.2 Commit Grupo 2, 2. [Nome do Grupo 2], 3. Execute Tests (Unit / Integration / E2E), 4. Pre-PR Checklist, 5. Create PR (+1 more)

### Community 5 - "6.2. Funcionalidades"
Cohesion: 0.22
Nodes (9): 6.1. Objetivo, 6.2. Funcionalidades, 6.3. Critérios de aceite, 6. Módulo Members — Secretaria e membros, Cadastro, Exportação, Família, Importação CSV (+1 more)

### Community 6 - "Genova Church — Instruções para Agentes de IA"
Cohesion: 0.05
Nodes (37): ADDED Requirements, Delta Spec: fundacao, Requirement: Acessibilidade WCAG 2.2 AA, Requirement: Ambiente local em containers, Requirement: Cabeçalhos de segurança e isolamento por igreja, Requirement: Erros semânticos, Requirement: Fase 7 isolada, Requirement: Idempotência de mutações (+29 more)

### Community 7 - "5. Módulo de autenticação e usuários"
Cohesion: 0.25
Nodes (8): 5.1. Objetivo, 5.2. Cadastro inicial, 5.3. Fluxo de primeiro acesso, 5.4. Funcionalidades, 5.5. Critérios de aceite, 5. Módulo de autenticação e usuários, Entidade Membro, Entidade Usuário

### Community 8 - "Delta Spec: [Capability Name]"
Cohesion: 0.25
Nodes (7): ADDED Requirements, Delta Spec: [Capability Name], MODIFIED Requirements, REMOVED Requirements, Requirement: [Nome do requisito], Scenario: [Caminho feliz], Scenario: [Caso de borda / erro]

### Community 9 - "15. Fases de desenvolvimento"
Cohesion: 0.29
Nodes (7): 15. Fases de desenvolvimento, Evoluções posteriores, Fase 1 — Fundação, Fase 2 — Members, Fase 3 — Portal, Fase 4 — Comunicação e agenda, Fase 5 — Validação e publicação

### Community 10 - "Proposal: [Change Name]"
Cohesion: 0.29
Nodes (6): Capabilities & Impact, Out of Scope, Proposal: [Change Name], Success Criteria, What Changes, Why

### Community 11 - "12. Requisitos não funcionais"
Cohesion: 0.33
Nodes (6): 12.1. Segurança, 12.2. LGPD, 12.3. Desempenho, 12.4. Responsividade, 12.5. Disponibilidade e recuperação, 12. Requisitos não funcionais

### Community 12 - "Design: [Change Name]"
Cohesion: 0.33
Nodes (5): Context & Constraints, Contracts & Data Model, Design: [Change Name], Risks & Mitigations, Technical Decisions

### Community 13 - "10. Administração e permissões"
Cohesion: 0.40
Nodes (5): 10.1. Objetivo, 10.2. Perfis iniciais, 10.3. Regras, 10.4. Auditoria, 10. Administração e permissões

### Community 14 - "13. Arquitetura proposta"
Cohesion: 0.40
Nodes (5): 13.1. Estratégia, 13.2. Tecnologias, 13.3. Organização lógica, 13.4. Banco de dados, 13. Arquitetura proposta

### Community 15 - "7. Portal do membro"
Cohesion: 0.40
Nodes (5): 7.1. Objetivo, 7.2. Painel inicial, 7.3. Perfil, 7.4. Critérios de aceite, 7. Portal do membro

### Community 16 - "9. Módulo Events — Agenda e eventos"
Cohesion: 0.40
Nodes (5): 9.1. Objetivo, 9.2. Funcionalidades, 9.3. Regras, 9.4. Critérios de aceite, 9. Módulo Events — Agenda e eventos

### Community 17 - "3. Escopo do produto"
Cohesion: 0.50
Nodes (4): 3.1. MVP — primeira versão, 3.2. Critério de conclusão do MVP, 3. Escopo do produto, Fora do MVP

### Community 18 - "4. Identidade visual e experiência"
Cohesion: 0.50
Nodes (4): 4.1. Direção visual, 4.2. Regras de experiência, 4. Identidade visual e experiência, Paleta inicial

### Community 19 - "ADDED Requirements"
Cohesion: 0.05
Nodes (36): ADDED Requirements, Delta Spec: financeiro, Requirement: Comprovantes por URL assinada, Requirement: Confirmação de oferta EBD, Requirement: Cálculo de repasse missionário, Requirement: Estorno, Requirement: Fechamento mensal, Requirement: Lançamentos imutáveis por fundo (+28 more)

### Community 20 - "ADDED Requirements"
Cohesion: 0.07
Nodes (29): ADDED Requirements, Delta Spec: ebd, Requirement: Chamada dominical, Requirement: Chamada offline, Requirement: Classes e matrículas, Requirement: Conflitos por Last-Write-Wins, Requirement: Folha de chamada imprimível, Requirement: Oferta pendente da classe (+21 more)

### Community 21 - "Contracts & Data Model"
Cohesion: 0.06
Nodes (35): Ambiente Docker, Auth e sessão, Comandos dos gates (frontend), Como adicionar um módulo no frontend, Como um módulo entra no backend, Context & Constraints, Contracts & Data Model, Contrato com o frontend (+27 more)

### Community 22 - "ADDED Requirements"
Cohesion: 0.07
Nodes (27): ADDED Requirements, Delta Spec: escalas, Requirement: Bloqueio de conflito, Requirement: Consulta online, offline e impressão, Requirement: Cultos, Requirement: Gestão de escala por ministério, Requirement: Substituição, Requirement: Vínculos de ministério (+19 more)

### Community 23 - "ADDED Requirements"
Cohesion: 0.07
Nodes (26): ADDED Requirements, Delta Spec: membros-lgpd, Requirement: Anonimização, Requirement: Auditoria de leitura sensível, Requirement: Busca com escopo e máscara, Requirement: Cadastro de membros com consentimento, Requirement: Exportação do titular, Requirement: Inativação e retenção (+18 more)

### Community 24 - "Requirement: Sessão e chave offline"
Cohesion: 0.08
Nodes (25): ADDED Requirements, Delta Spec: auth-rbac, Requirement: Autenticação de desenvolvimento, Requirement: Convite de primeiro acesso, Requirement: Matriz de permissões, Requirement: Sessão e chave offline, Scenario: Ambiente errado, Scenario: Ação negada (+17 more)

### Community 25 - "Requirement: Lotes atômicos e idempotentes"
Cohesion: 0.10
Nodes (20): ADDED Requirements, Delta Spec: importacao, Requirement: Lotes atômicos e idempotentes, Requirement: Parse no navegador com preview, Requirement: Permissão por tipo, Scenario: Arquivo inválido, Scenario: Arquivo válido, Scenario: CPF repetido (+12 more)

### Community 26 - "Requirement: Gestão de células"
Cohesion: 0.12
Nodes (15): ADDED Requirements, Delta Spec: celulas, Requirement: Gestão de células, Requirement: Reunião semanal, Requirement: Visibilidade das células, Scenario: Criar célula, Scenario: Célula alheia, Scenario: Dados inválidos (+7 more)

### Community 27 - "Tasks: mvp-gestao-eclesiastica"
Cohesion: 0.17
Nodes (11): 0. Branch, 1. Fase 1 - Fundação (specs `fundacao`, `auth-rbac`), 2. Fase 2 - Membros e LGPD (spec `membros-lgpd`), 3. Fase 3 - EBD online e offline (spec `ebd`), 4. Fase 4 - Escalas e Células (specs `escalas`, `celulas`), 5. Fase 5 - Financeiro, Missões e Anexos (spec `financeiro`), 6. Fase 6 - Importação de legado (spec `importacao`), 7. Quality gates, E2E e evidências (+3 more)

### Community 28 - "Proposal: mvp-gestao-eclesiastica"
Cohesion: 0.29
Nodes (6): Capabilities & Impact, Out of Scope, Proposal: mvp-gestao-eclesiastica, Success Criteria, What Changes, Why

### Community 29 - "14. Estrutura de telas"
Cohesion: 0.50
Nodes (4): 14. Estrutura de telas, Portal do membro, Área administrativa, Área pública

### Community 30 - "1. Visão do produto"
Cohesion: 0.50
Nodes (4): 1.1. Objetivo, 1.2. Problemas que pretende resolver, 1.3. Princípios do produto, 1. Visão do produto

### Community 31 - "8. Módulo Notices — Comunicados"
Cohesion: 0.50
Nodes (4): 8.1. Objetivo, 8.2. Funcionalidades, 8.3. Critérios de aceite, 8. Módulo Notices — Comunicados

### Community 32 - "mod.rs"
Cohesion: 0.05
Nodes (52): Rc, Uuid, UuidV7Gen, ClockPort, IdentityProviderPort, IdPort, LogEvent, LogLevel (+44 more)

### Community 33 - "AppState"
Cohesion: 0.18
Nodes (14): AceitarConviteUseCase, CriarConviteUseCase, rotina_diaria(), Result, rotina_diaria(), Result, MailerPort, AppConfig (+6 more)

### Community 34 - "StorageError"
Cohesion: 0.10
Nodes (30): FileStoragePort, ObjectMeta, ObjectStorePort, PresignedUrl, DateTime, String, Utc, StorageError (+22 more)

### Community 35 - "Stmt"
Cohesion: 0.06
Nodes (54): DbError, DbValue, QueryResult, Row, From, Into, Option, Rc (+46 more)

### Community 36 - "Router"
Cohesion: 0.17
Nodes (12): Method, BTreeMap, Access, Idem, Route, BTreeMap, Option, Self (+4 more)

### Community 37 - "AppError"
Cohesion: 0.19
Nodes (9): AppError, FieldError, From, Into, Self, String, Value, Vec (+1 more)

### Community 38 - "mod.rs"
Cohesion: 0.07
Nodes (30): DbPort, db(), db_em(), Igreja, migrate(), migrated(), OsRandom, ReqwestTransport (+22 more)

### Community 39 - "domain.rs"
Cohesion: 0.22
Nodes (13): Competencia, data_iso_valida(), fmt_utc(), hoje_sao_paulo(), parse_utc(), DateTime, Option, Result (+5 more)

### Community 40 - "UuidV7Gen"
Cohesion: 0.05
Nodes (39): db, encryptedCache, outbox, ChaveIndisponivelError, Cifrado, decryptJson(), EncryptedCache, encryptJson() (+31 more)

### Community 41 - "auth.rs"
Cohesion: 0.08
Nodes (29): row(), aceite(), convite(), convite_cria_envia_e_aceita_uma_vez(), convites_desabilitados_sem_prod_cloud(), dev_auth_fora_de_dev_responde_500_sem_tocar_no_banco(), dev_auth_precedencia_e_recusas(), dev_usuarios_lista_ativos() (+21 more)

### Community 42 - "lib.rs"
Cohesion: 0.20
Nodes (18): converter_request(), converter_response(), dev_auth(), escolher_storage(), fetch(), montar_estado(), Option, Rc (+10 more)

### Community 43 - "pipeline.rs"
Cohesion: 0.21
Nodes (18): app(), autenticacao_rbac_e_params(), chave_de_idempotencia_invalida_ou_ausente(), chave_nova_executa_e_salva_ou_libera(), chave_repetida_reutilizada_ou_em_andamento(), com_chave(), como(), enviar() (+10 more)

### Community 44 - "hrana.mjs"
Cohesion: 0.31
Nodes (9): arg(), base, column(), execute(), pipeline(), waitForHealth(), main(), PERFIS (+1 more)

### Community 45 - "dto.rs"
Cohesion: 0.60
Nodes (4): AceitarConviteDto, CriarConviteDto, String, UsuarioDev

### Community 46 - "package.json"
Cohesion: 0.40
Nodes (4): dependencies, wrangler, name, private

### Community 82 - "devDependencies"
Cohesion: 0.06
Nodes (35): dependencies, vue, vue-i18n, vue-router, devDependencies, eslint, @eslint/js, eslint-plugin-vue (+27 more)

### Community 83 - "useAcesso.viewmodel.ts"
Cohesion: 0.15
Nodes (18): SairDeps, criar(), { polite, assertive }, useAcessoViewModel(), useBloqueioViewModel(), LogoutContexto, useLogoutViewModel(), { polite, assertive } (+10 more)

### Community 84 - "hrana.rs"
Cohesion: 0.15
Nodes (22): HttpTransport, TransportError, batch_devolve_um_resultado_por_statement(), batch_ok(), db(), erro_de_statement(), execute_ok(), falhas_de_transporte_viram_indisponivel() (+14 more)

### Community 85 - "sessao.rs"
Cohesion: 0.15
Nodes (14): Result, Uuid, hash_token(), LogoutUseCase, ObterSessaoAtualUseCase, Option, Perfil, Result (+6 more)

### Community 86 - "value_objects.rs"
Cohesion: 0.17
Nodes (9): Cpf, dv_ok(), Email, MoneyCentavos, Result, Self, String, Uuid (+1 more)

### Community 87 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, isolatedModules, jsx, lib, module, moduleResolution, noEmit, noFallthroughCasesInSwitch (+11 more)

### Community 88 - "Router"
Cohesion: 0.15
Nodes (11): register(), register_dev(), register(), register(), register(), register(), register(), register() (+3 more)

### Community 89 - "AppShell.vue"
Cohesion: 0.12
Nodes (15): barra, contraste, gaveta, itens, nome, online, perfil, route (+7 more)

### Community 90 - "session.ts"
Cohesion: 0.18
Nodes (15): SessaoDto, UsuarioDev, sessao(), menu, createSession(), DadosSessao, Escopo, Perfil (+7 more)

### Community 91 - "Inicio.page.vue"
Cohesion: 0.18
Nodes (14): createAuthRepository(), createSaudeRepository(), SaudeRepository, EstadoSistema, verificarSistema(), InicioContexto, useInicioViewModel(), cores (+6 more)

### Community 92 - "helpers.spec.ts"
Cohesion: 0.17
Nodes (13): emit, id, painel, props, { t }, useFocusTrap(), destinoSeguro(), focarPrimeiroInvalido() (+5 more)

### Community 93 - "components.spec.ts"
Cohesion: 0.12
Nodes (14): global, i18n, attrs, describedBy, gerado, id, props, emit (+6 more)

### Community 94 - "HttpRequest"
Cohesion: 0.22
Nodes (13): Atendimento, chave_idempotencia(), rotas(), HandlerFuture, Option, Result, Self, String (+5 more)

### Community 95 - "main.ts"
Cohesion: 0.20
Nodes (11): i18n, messages, registry, createAppRouter(), registrarServiceWorker(), app, router, Destino (+3 more)

### Community 96 - "AppIcon.vue"
Cohesion: 0.20
Nodes (9): { t }, { t }, IconName, props, tons, id, tons, route (+1 more)

### Community 97 - "Bloqueado.page.vue"
Cohesion: 0.13
Nodes (13): sessaoDeps, route, router, { t, te }, { usuarios, carregando, erro, entrando, carregar, entrar }, online, { reconectando, reconectar }, route (+5 more)

### Community 98 - "module.ts"
Cohesion: 0.20
Nodes (7): itensDaBarraInferior(), montarRegistry(), Registry, AppModule, MenuItem, RouteMeta, vue-router

### Community 99 - "RequestContext"
Cohesion: 0.29
Nodes (11): autenticar(), Credenciais, dev_auth(), Option, Result, String, session_auth(), RequestContext (+3 more)

### Community 100 - "routes.rs"
Cohesion: 0.26
Nodes (12): aceitar_convite(), cookie(), criar_convite(), dev_usuarios(), logout(), me(), HandlerFuture, String (+4 more)

### Community 101 - "carregar-sessao.ts"
Cohesion: 0.27
Nodes (7): AuthRepository, carregarSessao(), SessaoDeps, entrarComoUsuarioDev(), listarUsuariosDev(), AcessoContexto, DevUserStore

### Community 102 - "Perfil"
Cohesion: 0.27
Nodes (7): Escopo, Perfil, Permissao, PermissaoPolicy, Option, Self, Vec

### Community 103 - "App"
Cohesion: 0.26
Nodes (5): App, enviar(), requisicao(), upload(), upload_e_download_por_url_assinada()

### Community 104 - "local_storage.rs"
Cohesion: 0.29
Nodes (9): health(), HandlerFuture, autorizar(), download(), register(), HandlerFuture, Result, upload() (+1 more)

### Community 105 - "test.ts"
Cohesion: 0.24
Nodes (8): capturar(), EVIDENCIAS, Fixtures, Perfil, test, MENU, MODULOS, Page

### Community 106 - "package.json"
Cohesion: 0.20
Nodes (9): devDependencies, @axe-core/playwright, @playwright/test, @types/node, name, private, scripts, test (+1 more)

### Community 107 - "Drawer.vue"
Cohesion: 0.25
Nodes (5): { t }, emit, painel, props, { t }

### Community 108 - "executar"
Cohesion: 0.38
Nodes (5): executar(), ResumoRotina, Result, rotina(), Result

### Community 109 - "auth_it.rs"
Cohesion: 0.38
Nodes (4): cookie(), me(), String, sessao_chave_offline_e_logout()

### Community 110 - "App.vue"
Cohesion: 0.33
Nodes (3): bloqueado, route, { t }

### Community 111 - "sair.ts"
Cohesion: 0.53
Nodes (5): clear(), count(), flush(), ResultadoSaida, sair()

### Community 112 - "Tabs.vue"
Cohesion: 0.40
Nodes (5): aoTeclar(), base, emit, lista, props

## Knowledge Gaps
- **475 isolated node(s):** `name`, `private`, `wrangler`, `base`, `EVIDENCIAS` (+470 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppError` connect `AppError` to `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)`, `AppState`, `StorageError`, `RequestContext`, `Stmt`, `domain.rs`, `local_storage.rs`, `executar`, `mod.rs`, `sessao.rs`, `value_objects.rs`, `HttpRequest`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **Why does `AppState` connect `AppState` to `mod.rs`, `StorageError`, `Stmt`, `RequestContext`, `Router`, `mod.rs`, `App`, `local_storage.rs`, `routes.rs`, `lib.rs`, `executar`, `sessao.rs`, `HttpRequest`?**
  _High betweenness centrality (0.070) - this node is a cross-community bridge._
- **Why does `Acao` connect `Router` to `session.ts`, `Perfil`, `module.ts`?**
  _High betweenness centrality (0.047) - this node is a cross-community bridge._
- **What connects `name`, `private`, `wrangler` to the rest of the system?**
  _475 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)` be split into smaller, more focused modules?**
  _Cohesion score 0.13 - nodes in this community are weakly interconnected._
- **Should `PRD — Genova Church` be split into smaller, more focused modules?**
  _Cohesion score 0.047619047619047616 - nodes in this community are weakly interconnected._
- **Should `Genova Church — Instruções para Agentes de IA` be split into smaller, more focused modules?**
  _Cohesion score 0.05263157894736842 - nodes in this community are weakly interconnected._
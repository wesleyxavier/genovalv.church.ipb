# Graph Report - telas-design  (2026-12-14)

## Corpus Check
- 341 files · ~564,859 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3338 nodes · 8284 edges · 171 communities (170 shown, 1 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 178 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `dede52a8`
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
- mod.rs
- mod.rs
- mod.rs
- mod.rs
- mod.rs
- mod.rs
- mod.rs
- mod.rs
- mod.rs
- mod.rs
- celulas.rs
- ebd.rs
- escalas.rs
- financeiro.rs
- importacao.rs
- membros.rs
- dto.rs
- dto.rs
- dto.rs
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
- local_storage.rs
- QueryResult
- platform.rs
- domain.rs
- rbac.rs
- UuidV7Gen
- Tabs.vue
- ClockPort
- FormField.vue
- DataTable.vue
- SkipLink.vue
- parse_utc
- financeiro.rs
- mod.rs
- OutboxQueue
- lib.rs
- financeiro_it.rs
- routes.rs
- useEscalas.viewmodel.ts
- routes.rs
- routes.rs
- EscalasRepository
- fundacao_it.rs
- .validar
- registry.ts
- coluna
- mod.rs
- createApiClient
- App.vue
- 6. Regras de Negócio e Domínio
- 8. Modelagem Estrita de Banco de Dados (Turso / libSQL)
- lib.rs
- MembroFicha.page.vue
- mod.rs
- ADDED Requirements
- EncryptedCache
- ADDED Requirements
- ADDED Requirements
- apiError.ts
- Requirement: Gestão de comunicados
- ADDED Requirements
- ADDED Requirements
- Tasks: telas-design
- normalizar
- Design: telas-design
- Proposal: telas-design
- NavList.vue
- PRD — Genova Church: telas do design
- useHighContrast.ts
- 4. Segurança, Autenticação, Sessão e LGPD

## God Nodes (most connected - your core abstractions)
1. `AppError` - 232 edges
2. `AppState` - 83 edges
3. `RequestContext` - 80 edges
4. `HandlerInput` - 71 edges
5. `Tradutor` - 62 edges
6. `HttpResponse` - 60 edges
7. `Session` - 59 edges
8. `HttpRequest` - 55 edges
9. `Stmt` - 50 edges
10. `DbError` - 48 edges

## Surprising Connections (you probably didn't know these)
- `cpf()` --indirect_call--> `tamanho()`  [INFERRED]
  e2e/specs/importacao.spec.ts → frontend-vue/src/modules/importacao/use-cases/conferir.ts
- `capturar()` --references--> `Page`  [EXTRACTED]
  e2e/fixtures/test.ts → frontend-vue/src/shared/http/apiClient.ts
- `titulo()` --references--> `Page`  [EXTRACTED]
  e2e/specs/celulas.spec.ts → frontend-vue/src/shared/http/apiClient.ts
- `titulo()` --references--> `Page`  [EXTRACTED]
  e2e/specs/ebd.spec.ts → frontend-vue/src/shared/http/apiClient.ts
- `titulo()` --references--> `Page`  [EXTRACTED]
  e2e/specs/financeiro.spec.ts → frontend-vue/src/shared/http/apiClient.ts

## Import Cycles
- 1-file cycle: `backend-rust/crates/core/tests/suite/rbac.rs -> backend-rust/crates/core/tests/suite/rbac.rs`

## Communities (171 total, 1 thin omitted)

### Community 0 - "PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)"
Cohesion: 0.09
Nodes (22): App, Atendimento, chave_idempotencia(), rotas(), HandlerFuture, Option, Result, Self (+14 more)

### Community 1 - "genova-church-proposta-original.md"
Cohesion: 0.25
Nodes (7): 16. Estratégia de testes, 17. Indicadores de sucesso do MVP, 18. Decisões e pendências, 19. Definição final do MVP, 2. Público e atores, PRD — Genova Church, Sistema de Gestão e Relacionamento da Igreja

### Community 2 - "PRD — Genova Church"
Cohesion: 0.14
Nodes (14): 10.1 Estrutura `docker-compose.yml` na Raiz do Projeto, 10.2 Sequência de Execução e Quality Gates (Obrigatórios para Conclusão), 10. Ambiente Local Docker & Execução Automatizada de Testes, 1. Visão Geral do Produto e Contexto Operacional, 2. Topologia de Infraestrutura (Produção Custo Zero vs. Ambiente Local Docker), 3. Requisitos Não-Funcionais de Acessibilidade (WCAG 2.2 AA), 5. Matriz de Permissões RBAC (Decisão D5), 7.1 Separação de Crates (Decisão B6 — Cobertura Unitária 100% Nativa) (+6 more)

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
Cohesion: 0.05
Nodes (74): escopo, analisarNoWorker(), estaOnline(), importacaoRepo, retomada, tradutor, traduzir, analise() (+66 more)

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
Cohesion: 0.04
Nodes (45): Ambiente Docker, Auth e sessão, Comandos dos gates (frontend), Como adicionar um módulo no frontend, Como um módulo entra no backend, Context & Constraints, Contracts & Data Model, Contrato com o frontend (+37 more)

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
Cohesion: 0.11
Nodes (23): ProviderError, Vec, StoredObject, affected(), CallKind, DbCall, FakeDb, FakeMailer (+15 more)

### Community 33 - "AppState"
Cohesion: 0.09
Nodes (22): emit, { itens, enviando, descartando, carregar, enviar, confirmarDescarte, encerrar }, { t, te }, ebdDeps, tradutor, CONTADORES, useClassesViewModel(), usePendenciasViewModel() (+14 more)

### Community 34 - "StorageError"
Cohesion: 0.12
Nodes (19): FileStoragePort, ObjectMeta, ObjectStorePort, PresignedUrl, DateTime, String, Utc, falha() (+11 more)

### Community 35 - "Stmt"
Cohesion: 0.19
Nodes (11): DbValue, From, Into, Option, Result, Self, String, T (+3 more)

### Community 36 - "Router"
Cohesion: 0.12
Nodes (20): register(), register(), register(), register(), lote(), register(), HandlerFuture, register() (+12 more)

### Community 37 - "AppError"
Cohesion: 0.14
Nodes (13): professor_invalido(), operacao_protegida(), executar(), ResumoRotina, Result, AppError, From, Into (+5 more)

### Community 38 - "mod.rs"
Cohesion: 0.14
Nodes (20): afetou(), conflito(), Escrita, item_conflitante(), ItemGravado, linhas(), Ocupacao, Candidato (+12 more)

### Community 39 - "domain.rs"
Cohesion: 0.18
Nodes (31): acao(), anonimizacao_apaga_vinculos_e_protege(), atualizacao_respeita_perfil_protegido(), atualizar(), cadastro(), cadastro_cpf_duplicado_e_falha_de_banco(), cadastro_grava_consentimento_e_nao_devolve_pii(), cadastro_recusas() (+23 more)

### Community 40 - "UuidV7Gen"
Cohesion: 0.15
Nodes (15): ChaveIndisponivelError, Cifrado, importKey(), createDbProvider(), DbProvider, StoreName, B64, fila() (+7 more)

### Community 41 - "auth.rs"
Cohesion: 0.20
Nodes (18): aceite(), convite(), convite_cria_envia_e_aceita_uma_vez(), convite_falhas(), convites_desabilitados_sem_prod_cloud(), dev_auth_fora_de_dev_responde_500_sem_tocar_no_banco(), dev_auth_precedencia_e_recusas(), dev_usuarios_lista_ativos() (+10 more)

### Community 42 - "lib.rs"
Cohesion: 0.06
Nodes (74): OutboxItem, Sender, AGORA, alunos, classe, fakeRepo(), pacote(), pessoas (+66 more)

### Community 43 - "pipeline.rs"
Cohesion: 0.29
Nodes (16): app(), autenticacao_rbac_e_params(), chave_de_idempotencia_invalida_ou_ausente(), chave_nova_executa_e_salva_ou_libera(), chave_repetida_reutilizada_ou_em_andamento(), com_chave(), como(), eco() (+8 more)

### Community 44 - "hrana.mjs"
Cohesion: 0.08
Nodes (26): arg(), base, column(), execute(), pipeline(), waitForHealth(), main(), linhas (+18 more)

### Community 45 - "dto.rs"
Cohesion: 0.60
Nodes (4): AceitarConviteDto, CriarConviteDto, String, UsuarioDev

### Community 46 - "package.json"
Cohesion: 0.40
Nodes (4): dependencies, wrangler, name, private

### Community 48 - "mod.rs"
Cohesion: 0.19
Nodes (17): alcance(), ConsultarCelulasUseCase, GerenciarCelulasUseCase, lider_invalido(), repositorio(), resolver(), ReuniaoUseCase, CelulaDetalhe (+9 more)

### Community 49 - "mod.rs"
Cohesion: 0.16
Nodes (24): Aluno, ChamadaRegistrada, classe_visivel(), ClasseComAlunos, ConsultarChamadaUseCase, DetalharClasseUseCase, FolhaChamada, ListarClassesUseCase (+16 more)

### Community 50 - "mod.rs"
Cohesion: 0.16
Nodes (22): agora(), CultosUseCase, EscalasUseCase, PacoteOffline, PacoteOfflineUseCase, pessoa_invalida(), repositorio(), resolver() (+14 more)

### Community 51 - "mod.rs"
Cohesion: 0.27
Nodes (14): DbError, decode_error(), decode_result(), decode_value(), encode_stmt(), encode_value(), erro_sql(), protocolo() (+6 more)

### Community 52 - "mod.rs"
Cohesion: 0.06
Nodes (45): sincronizarEscalas(), admin(), anterior, candidatos, culto, item, lider(), ministerios (+37 more)

### Community 53 - "mod.rs"
Cohesion: 0.07
Nodes (52): Aluno, Campo, Chamada, ChamadaEntrada, Classe, ClasseDetalhe, ClasseEntrada, DadosChamada (+44 more)

### Community 54 - "mod.rs"
Cohesion: 0.14
Nodes (22): AlteracaoEntrada, Candidato, Conflito, ConflitoEscalaPolicy, Culto, CultoEntrada, DadosCulto, DadosItem (+14 more)

### Community 55 - "mod.rs"
Cohesion: 0.12
Nodes (34): Anexo, Balancete, CalculoMissoesService, Compromisso, CompromissoEntrada, ConfirmacaoEntrada, DadosCompromisso, DadosEstorno (+26 more)

### Community 56 - "mod.rs"
Cohesion: 0.21
Nodes (24): Fakes, codigos(), com_fundos(), corpo(), envelope_do_lote_e_validado(), enviar(), erro(), falhas_da_transacao_de_membros() (+16 more)

### Community 57 - "mod.rs"
Cohesion: 0.06
Nodes (59): Acesso, Alcance, Contribuicao, DadosMembro, Exportacao, Filtro, MembroBasico, MembroCompleto (+51 more)

### Community 60 - "celulas.rs"
Cohesion: 0.18
Nodes (15): celula(), celulas_stmt(), Gravacao, linhas(), Alcance, CelulaDetalhe, DadosReuniao, Option (+7 more)

### Community 61 - "ebd.rs"
Cohesion: 0.08
Nodes (29): bloqueado, route, i18n, messages, registry, createAppRouter(), registrarServiceWorker(), app (+21 more)

### Community 62 - "escalas.rs"
Cohesion: 0.08
Nodes (35): admin(), AGORA(), celula, lider(), montar(), pessoas, reuniao, sessao() (+27 more)

### Community 63 - "financeiro.rs"
Cohesion: 0.14
Nodes (24): coletar(), compromisso(), Confirmacao, DadosBalancete, Estorno, fechamento(), fechamentos_stmt(), inseriu() (+16 more)

### Community 64 - "importacao.rs"
Cohesion: 0.09
Nodes (17): { t }, sessaoDeps, route, router, { t, te }, { usuarios, carregando, erro, entrando, carregar, entrar }, online, { reconectando, reconectar } (+9 more)

### Community 65 - "membros.rs"
Cohesion: 0.08
Nodes (32): baixar(), estaOnline(), financeiroRepo, tradutor, traduzir, SaldoFundo, CATEGORIAS, COLUNAS (+24 more)

### Community 71 - "dto.rs"
Cohesion: 0.28
Nodes (22): chamada_sem_chave_turma_alheia_ou_aluno_de_fora_nao_grava(), chave_nova(), consultar_chamada_vazia_ou_registrada(), consultas_de_chamada(), corpo_chamada(), criar_e_atualizar_classe(), detalhar_traz_alunos_e_turma_alheia_nao_existe(), detalhe() (+14 more)

### Community 77 - "dto.rs"
Cohesion: 0.16
Nodes (14): Celula, csv(), escapar(), folha(), xlsx(), mesAnterior(), CABECALHO, campoArquivo() (+6 more)

### Community 79 - "dto.rs"
Cohesion: 0.17
Nodes (9): Cpf, dv_ok(), Email, MoneyCentavos, Result, Self, String, Uuid (+1 more)

### Community 82 - "devDependencies"
Cohesion: 0.05
Nodes (42): dependencies, papaparse, read-excel-file, vue, vue-i18n, vue-router, devDependencies, eslint (+34 more)

### Community 83 - "useAcesso.viewmodel.ts"
Cohesion: 0.21
Nodes (15): chamar(), lww_por_campo_e_por_presenca_em_uma_unica_chamada(), marcado(), matriculas_classes_e_pacote_offline(), oferta_pendente_atualiza_zera_e_confirmada_nao_muda(), presenca(), presente(), reenvio_com_a_mesma_chave_nao_duplica() (+7 more)

### Community 84 - "hrana.rs"
Cohesion: 0.23
Nodes (17): TransportError, batch_devolve_um_resultado_por_statement(), batch_ok(), db(), erro_de_statement(), execute_ok(), falhas_de_transporte_viram_indisponivel(), ok() (+9 more)

### Community 85 - "sessao.rs"
Cohesion: 0.11
Nodes (24): AceitarConviteUseCase, CriarConviteUseCase, Result, Uuid, autenticar(), Credenciais, dev_auth(), Option (+16 more)

### Community 86 - "value_objects.rs"
Cohesion: 0.06
Nodes (58): ImportarLoteLegadoUseCase, repetido(), Gravacao, Lote, Result, ResultadoLote, T, Uuid (+50 more)

### Community 87 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, isolatedModules, jsx, lib, module, moduleResolution, noEmit, noFallthroughCasesInSwitch (+11 more)

### Community 88 - "Router"
Cohesion: 0.20
Nodes (25): atualizar_compromisso(), balancete(), compromissos(), comprovante(), confirmar(), consulta(), criar_compromisso(), estornar() (+17 more)

### Community 89 - "AppShell.vue"
Cohesion: 0.12
Nodes (18): barra, contraste, gaveta, itens, nome, online, perfil, route (+10 more)

### Community 90 - "session.ts"
Cohesion: 0.08
Nodes (36): AuthRepository, SessaoDto, UsuarioDev, carregarSessao(), SessaoDeps, entrarComoUsuarioDev(), listarUsuariosDev(), clear() (+28 more)

### Community 91 - "Inicio.page.vue"
Cohesion: 0.14
Nodes (14): { t }, { t }, cores, descricoes, { nome, perfil, atalhos, sessaoAte, aparelhoAte, sistema, verificar }, { t }, tons, IconName (+6 more)

### Community 92 - "helpers.spec.ts"
Cohesion: 0.21
Nodes (13): StorageError, Assinado, chave_valida(), content_type_valido(), decode_hex(), LocalDiskStorageAdapter, Option, Rc (+5 more)

### Community 93 - "components.spec.ts"
Cohesion: 0.06
Nodes (29): variantes, createMembrosRepository(), VINCULOS, useMembrosListViewModel(), { form, novo, admin, carregando, salvando, erro, campos, carregar, salvar }, formulario, PERFIS, router (+21 more)

### Community 94 - "HttpRequest"
Cohesion: 0.06
Nodes (53): AGORA(), balancete(), compromisso, fakeRepo(), fechamento, fundos, lancamento, montar() (+45 more)

### Community 95 - "main.ts"
Cohesion: 0.29
Nodes (19): anonimizacao_preserva_historico(), auditorias(), cadastrar(), cadastro_cpf_unico_por_igreja_e_busca_literal(), como(), consultar(), corpo(), escopos_de_celula_e_equipe() (+11 more)

### Community 96 - "AppIcon.vue"
Cohesion: 0.25
Nodes (19): QueryResult, alterar_substituir_e_remover_item(), candidatos_marcam_quem_esta_ocupado(), conflitado(), consulta_de_cultos(), criar_atualizar_e_excluir_culto(), enviar(), equipe_usa_a_propria_tabela() (+11 more)

### Community 97 - "Bloqueado.page.vue"
Cohesion: 0.14
Nodes (25): Row, Rc, row(), membro(), Option, sessao(), sessao_com_dados_corrompidos(), sessao_guard() (+17 more)

### Community 98 - "module.ts"
Cohesion: 0.33
Nodes (5): 1. Anotações do dono (2026-12-13), 2. Decisões fechadas, 3. Recorte (provisório), 4. Pendências, PRD — Genova Church

### Community 99 - "RequestContext"
Cohesion: 0.13
Nodes (30): acesso(), alcance(), alvo_de_desligamento(), alvo_editavel(), AnonimizarMembroUseCase, AtualizarMembroUseCase, CadastrarMembroUseCase, DetalharMembroUseCase (+22 more)

### Community 100 - "routes.rs"
Cohesion: 0.21
Nodes (23): alterar(), atualizar(), candidatos(), criar(), desvincular(), escalar(), escalas(), excluir() (+15 more)

### Community 101 - "carregar-sessao.ts"
Cohesion: 0.18
Nodes (3): EbdRepository, ClasseContexto, ClasseFormContexto

### Community 102 - "Perfil"
Cohesion: 0.27
Nodes (7): Escopo, Perfil, Permissao, PermissaoPolicy, Option, Self, Vec

### Community 103 - "App"
Cohesion: 0.11
Nodes (18): celulaId, { t }, vm, {
  classe,
  historico,
  busca,
  sugestoes,
  carregando,
  ocupado,
  erro,
  removendo,
  gerencia,
  registra,
  carregar,
  matricular,
  confirmarRemocao,
}, classeId, { t }, useExportacaoViewModel(), cadastro (+10 more)

### Community 104 - "local_storage.rs"
Cohesion: 0.15
Nodes (19): aceitar_convite(), cookie(), criar_convite(), dev_usuarios(), logout(), me(), register(), register_dev() (+11 more)

### Community 105 - "test.ts"
Cohesion: 0.29
Nodes (6): ALUNOS, criadas, HEADERS, hoje(), noServidor(), titulo()

### Community 106 - "package.json"
Cohesion: 0.20
Nodes (9): devDependencies, @axe-core/playwright, @playwright/test, @types/node, name, private, scripts, test (+1 more)

### Community 107 - "Drawer.vue"
Cohesion: 0.22
Nodes (17): rows(), celula_e_reuniao_validam_campos(), codigo(), corpo_celula(), corpo_reuniao(), detalhe(), enviar(), lider_ve_somente_as_suas_celulas() (+9 more)

### Community 108 - "executar"
Cohesion: 0.44
Nodes (13): bloqueia_sobreposicao_aceita_adjacente_e_protege_o_culto(), chamar(), culto(), escalacoes_concorrentes_gravam_somente_uma(), escalar(), id_de(), lider_gere_somente_o_proprio_ministerio(), Option (+5 more)

### Community 109 - "auth_it.rs"
Cohesion: 0.27
Nodes (16): Stmt, apagar_sessao(), criar_convite(), criar_sessao(), limpar_sessoes_expiradas(), membro_ativo(), NovaSessao, renovar_sessao() (+8 more)

### Community 110 - "App.vue"
Cohesion: 0.09
Nodes (23): HttpResponse, Self, T, Value, Vec, codigo(), String, codigo() (+15 more)

### Community 111 - "sair.ts"
Cohesion: 0.21
Nodes (7): itensDaBarraInferior(), Registry, AppModule, MenuItem, RouteMeta, Sincronizador, vue-router

### Community 112 - "Tabs.vue"
Cohesion: 0.43
Nodes (5): HttpTransport, enviar(), FetchTransport, Result, String

### Community 113 - ".header"
Cohesion: 0.21
Nodes (10): capturar(), EVIDENCIAS, Fixtures, Perfil, test, MENU, MODULOS, cadastrar() (+2 more)

### Community 114 - "mod.rs"
Cohesion: 0.29
Nodes (12): contagens(), corpo(), enviar(), erro(), membro(), membros_em_lote_atomico_idempotente_e_sem_cpf_repetido(), Option, String (+4 more)

### Community 120 - "local_storage.rs"
Cohesion: 0.09
Nodes (21): celulasRepo, tradutor, DIAS, enviar(), formulario, route, router, { t } (+13 more)

### Community 121 - "QueryResult"
Cohesion: 0.13
Nodes (16): offlineDeps, tradutor, online, PERIODOS, { t }, vm, { t }, vm (+8 more)

### Community 122 - "platform.rs"
Cohesion: 0.09
Nodes (19): ClockPort, IdentityProviderPort, LogEvent, LogLevel, RandomPort, Option, String, Uuid (+11 more)

### Community 123 - "domain.rs"
Cohesion: 0.12
Nodes (11): Rc, Uuid, UuidV7Gen, IdPort, seq_ids(), competencia_usa_sao_paulo(), instante(), DateTime (+3 more)

### Community 124 - "rbac.rs"
Cohesion: 0.12
Nodes (25): agora(), BaixarComprovanteUseCase, comprovante_invalido(), ConfirmarOfertaEbdUseCase, ConsultarFinanceiroUseCase, CriarLancamentoUseCase, EstornarLancamentoUseCase, FecharMesUseCase (+17 more)

### Community 125 - "UuidV7Gen"
Cohesion: 0.25
Nodes (6): IdempotencyOutcome, IdempotencyPort, String, Rc, Result, SqlIdempotency

### Community 126 - "Tabs.vue"
Cohesion: 0.16
Nodes (10): lerArmazenamento(), prontoParaOffline(), aluno(), criados, diaLivre(), emDias(), HEADERS, titulo() (+2 more)

### Community 127 - "ClockPort"
Cohesion: 0.11
Nodes (16): parse_utc(), Option, FixedClock, DateTime, Self, Utc, chamada_valida_limita_o_futuro_e_recusa_valores_invalidos(), retencao_por_vinculo_e_termo() (+8 more)

### Community 128 - "FormField.vue"
Cohesion: 0.29
Nodes (5): enviar(), requisicao(), upload(), upload_e_download_por_url_assinada(), url_de_envio_ainda_valida_nao_sobrescreve_o_arquivo()

### Community 129 - "DataTable.vue"
Cohesion: 0.07
Nodes (47): { t }, { t }, basico, completa, AcaoSituacao, Cadastro, Consulta, Contribuicao (+39 more)

### Community 130 - "SkipLink.vue"
Cohesion: 0.22
Nodes (9): 1. Fundação e acesso, 2. Membros e LGPD, 3. EBD, 4. Escalas, 5. Células, 6. Financeiro e missões, 7. Importação de legado, Evidências do MVP (PRD v11.0, Fases 1 a 6) (+1 more)

### Community 131 - "parse_utc"
Cohesion: 0.22
Nodes (9): Como executar, Estrutura, Genova Church, O que ficou fora, Perfis de desenvolvimento, Portas, Regras, Stack (+1 more)

### Community 132 - "financeiro.rs"
Cohesion: 0.31
Nodes (18): balancete_consolida_fundos_missoes_e_fechamento(), compromissos_criar_e_atualizar(), comprovante_url_anexo_e_download(), confirmacao_da_oferta(), dominio_valida_entradas_e_calcula_o_repasse(), enviar(), estorno_unico_e_nunca_de_estorno(), executar() (+10 more)

### Community 133 - "mod.rs"
Cohesion: 0.15
Nodes (18): DbPort, db(), db_em(), migrate(), migrated(), ReqwestTransport, Rc, Result (+10 more)

### Community 134 - "OutboxQueue"
Cohesion: 0.39
Nodes (6): AppConfig, DevAuthConfig, Option, Rc, String, Uuid

### Community 135 - "lib.rs"
Cohesion: 0.29
Nodes (4): HranaDb, Self, String, T

### Community 136 - "financeiro_it.rs"
Cohesion: 0.35
Nodes (15): admin(), assinada(), balancete(), chamar(), comprovante_por_url_assinada_e_limpeza_de_orfaos(), corpo(), Fundos, id_de() (+7 more)

### Community 137 - "routes.rs"
Cohesion: 0.27
Nodes (16): adicionar(), atualizar(), consulta(), corrigir(), criar(), detalhar(), id_do_caminho(), listar() (+8 more)

### Community 138 - "useEscalas.viewmodel.ts"
Cohesion: 0.06
Nodes (35): escalasRepo, enviar(), formulario, GRUPOS, route, { t }, vm, enviar() (+27 more)

### Community 139 - "routes.rs"
Cohesion: 0.30
Nodes (14): atualizar(), consultar(), criar(), desmatricular(), detalhar(), historico(), id_do_caminho(), listar() (+6 more)

### Community 140 - "routes.rs"
Cohesion: 0.30
Nodes (14): anonimizar(), atualizar(), criar(), detalhar(), exportar(), filtro(), id_do_caminho(), inativar() (+6 more)

### Community 141 - "EscalasRepository"
Cohesion: 0.25
Nodes (6): escrita(), HEADERS, item(), PDF, postar(), titulo()

### Community 143 - "fundacao_it.rs"
Cohesion: 0.17
Nodes (11): Igreja, Option, Uuid, stmt_membro(), criar(), erro(), idempotencia_executa_uma_vez(), lancamentos_sao_imutaveis_e_respeitam_o_fechamento() (+3 more)

### Community 144 - ".validar"
Cohesion: 0.19
Nodes (11): Competencia, data_iso_valida(), hoje_sao_paulo(), DateTime, Result, Self, String, Utc (+3 more)

### Community 145 - "registry.ts"
Cohesion: 0.25
Nodes (8): Comandos, Convenções, Fluxo de especificação, Genova Church — Instruções para Agentes de IA, Propósito, Regras de operação, Restrições, Stack

### Community 146 - "coluna"
Cohesion: 0.40
Nodes (5): 7.1. Objetivo, 7.2. Painel inicial, 7.3. Perfil, 7.4. Critérios de aceite, 7. Portal do membro

### Community 147 - "mod.rs"
Cohesion: 0.32
Nodes (7): marca(), criados, criarGrupo(), grupo(), HEADERS, titulo(), criarTurma()

### Community 148 - "createApiClient"
Cohesion: 0.60
Nodes (4): gate(), MSYS_NO_PATHCONV, quality-gates.sh script, tools()

### Community 149 - "App.vue"
Cohesion: 0.50
Nodes (4): Falhas encontradas antes da execução verde, Fora dos gates, Gates, Quality gates

### Community 150 - "6. Regras de Negócio e Domínio"
Cohesion: 0.50
Nodes (4): 6.1 Dinheiro e Datas (Decisões D2, D3, D4), 6.2 Financeiro, Fundos, Estornos e Missões (Decisões E1–E6), 6.3 Escalas de Culto e Importação de Legado (Decisões C6, C7), 6. Regras de Negócio e Domínio

### Community 151 - "8. Modelagem Estrita de Banco de Dados (Turso / libSQL)"
Cohesion: 0.21
Nodes (4): encryptJson(), OutboxDeps, OutboxQueue, semPayload()

### Community 152 - "lib.rs"
Cohesion: 0.24
Nodes (17): converter_request(), converter_response(), dev_auth(), escolher_storage(), fetch(), montar_estado(), Option, Rc (+9 more)

### Community 153 - "MembroFicha.page.vue"
Cohesion: 0.12
Nodes (14): { t }, abas, basicos, dados, { ficha, completa, acoes, carregando, erro, aba, pendente, ciente, podeConfirmar, enviando, carregar, confirmar }, id, privacidade, { t, te } (+6 more)

### Community 154 - "mod.rs"
Cohesion: 0.31
Nodes (12): Alcance, Celula, CelulaDetalhe, CelulaEntrada, DadosCelula, DadosReuniao, Participante, Reuniao (+4 more)

### Community 155 - "ADDED Requirements"
Cohesion: 0.18
Nodes (10): ADDED Requirements, Requirement: Auditoria, Requirement: Configurações, Requirement: Relatórios, Requirement: Usuários e permissões, Scenario: Bloqueio, Scenario: Contribuições, Scenario: Registro (+2 more)

### Community 156 - "EncryptedCache"
Cohesion: 0.29
Nodes (5): decryptJson(), EncryptedCache, run(), bruto(), Ambiente

### Community 157 - "ADDED Requirements"
Cohesion: 0.20
Nodes (9): ADDED Requirements, Requirement: Campos de senha desabilitados, Requirement: Primeiro acesso por convite, Requirement: Tela de entrada sem senha, Scenario: Ambiente local, Scenario: Campo visível, Scenario: Convite expirado ou usado, Scenario: Convite válido (+1 more)

### Community 158 - "ADDED Requirements"
Cohesion: 0.20
Nodes (9): ADDED Requirements, Requirement: Agenda, Requirement: Gestão de eventos, Requirement: Minhas inscrições, Scenario: Cancelamento, Scenario: Data inválida, Scenario: Evento cancelado ou encerrado, Scenario: Inscrição repetida (+1 more)

### Community 159 - "apiError.ts"
Cohesion: 0.33
Nodes (5): comReserva(), createApiClient(), cliente(), ApiFieldError, isRetriable()

### Community 160 - "Requirement: Gestão de comunicados"
Cohesion: 0.22
Nodes (8): ADDED Requirements, Requirement: Consulta de comunicados, Requirement: Gestão de comunicados, Scenario: Conteúdo com marcação, Scenario: Dados inválidos, Scenario: Publicação, Scenario: Rascunho, expirado ou retirado, Scenario: Sem permissão

### Community 161 - "ADDED Requirements"
Cohesion: 0.22
Nodes (8): ADDED Requirements, Requirement: Aniversariantes, Requirement: Painel administrativo, Requirement: Painel do membro, Scenario: Perfil sem acesso, Scenario: Sem conteúdo, Scenario: Sem data ou inativo, Scenario: Tarefas derivadas

### Community 162 - "ADDED Requirements"
Cohesion: 0.22
Nodes (8): ADDED Requirements, Requirement: Edição dos próprios dados, Requirement: Família, Requirement: Meu perfil, Scenario: Campo proibido, Scenario: Consulta, Scenario: Edição válida, Scenario: Vínculo

### Community 163 - "Tasks: telas-design"
Cohesion: 0.22
Nodes (8): 0. Branch, 1. Base e perfil, 2. Comunicados e eventos, 3. Painel e administração, 4. Testes, 5. Pre-PR, 6. Create PR, Tasks: telas-design

### Community 164 - "normalizar"
Cohesion: 0.29
Nodes (6): DateTime, Result, Self, Utc, horario_valido(), normalizar()

### Community 165 - "Design: telas-design"
Cohesion: 0.25
Nodes (7): Cobertura das telas, Context & Constraints, Contracts & Data Model, Decisões em aberto (proposta adotada), Design: telas-design, O que o design não desenha, Risks & Mitigations

### Community 166 - "Proposal: telas-design"
Cohesion: 0.29
Nodes (6): Capabilities & Impact, Out of Scope, Proposal: telas-design, Success Criteria, What Changes, Why

### Community 167 - "NavList.vue"
Cohesion: 0.40
Nodes (4): ativo(), emit, route, { t }

### Community 168 - "PRD — Genova Church: telas do design"
Cohesion: 0.40
Nodes (5): 1. Resumo, 2. Escopo, 3. Regras, 4. Specs, PRD — Genova Church: telas do design

### Community 169 - "useHighContrast.ts"
Cohesion: 0.67
Nodes (3): aplicar(), ativo, useHighContrast()

### Community 170 - "4. Segurança, Autenticação, Sessão e LGPD"
Cohesion: 0.67
Nodes (3): 4.1 Autenticação, Sessão e Chave Offline (Decisões A1–A8), 4.2 LGPD e Proteção de Dados Sensíveis (Decisões F1–F6), 4. Segurança, Autenticação, Sessão e LGPD

## Knowledge Gaps
- **748 isolated node(s):** `EbdRepository`, `ResultadoLote`, `name`, `private`, `wrangler` (+743 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **1 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppError` connect `AppError` to `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)`, `routes.rs`, `routes.rs`, `routes.rs`, `.validar`, `normalizar`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `celulas.rs`, `financeiro.rs`, `dto.rs`, `sessao.rs`, `value_objects.rs`, `Router`, `helpers.spec.ts`, `RequestContext`, `routes.rs`, `local_storage.rs`, `rbac.rs`?**
  _High betweenness centrality (0.224) - this node is a cross-community bridge._
- **Why does `AppState` connect `rbac.rs` to `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)`, `mod.rs`, `OutboxQueue`, `fundacao_it.rs`, `lib.rs`, `StorageError`, `Router`, `AppError`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `sessao.rs`, `value_objects.rs`, `Router`, `helpers.spec.ts`, `RequestContext`, `local_storage.rs`, `platform.rs`, `domain.rs`, `UuidV7Gen`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Why does `session_auth()` connect `sessao.rs` to `RequestContext`, `AppError`, `mod.rs`, `rbac.rs`, `ClockPort`?**
  _High betweenness centrality (0.048) - this node is a cross-community bridge._
- **What connects `EbdRepository`, `ResultadoLote`, `name` to the rest of the system?**
  _748 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)` be split into smaller, more focused modules?**
  _Cohesion score 0.09230769230769231 - nodes in this community are weakly interconnected._
- **Should `PRD — Genova Church` be split into smaller, more focused modules?**
  _Cohesion score 0.14285714285714285 - nodes in this community are weakly interconnected._
- **Should `Genova Church — Instruções para Agentes de IA` be split into smaller, more focused modules?**
  _Cohesion score 0.05263157894736842 - nodes in this community are weakly interconnected._
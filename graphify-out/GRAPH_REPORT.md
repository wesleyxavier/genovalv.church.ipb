# Graph Report - telas-design  (2026-12-14)

## Corpus Check
- 451 files · ~796,522 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 4235 nodes · 11050 edges · 193 communities (191 shown, 2 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 284 edges (avg confidence: 0.79)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `77c433df`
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
- mod.rs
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
- OutboxQueue
- comunicados.rs
- routes.rs
- eventos.rs
- .validar
- hoje_sao_paulo
- .validar
- useInicio.viewmodel.ts
- MembroItem
- FixedClock
- data_iso_valida
- EbdRepository
- Inicio.page.vue
- enviar
- enviar
- .post_json
- parse_utc

## God Nodes (most connected - your core abstractions)
1. `AppError` - 329 edges
2. `RequestContext` - 128 edges
3. `AppState` - 115 edges
4. `HandlerInput` - 107 edges
5. `Tradutor` - 95 edges
6. `Session` - 78 edges
7. `HttpRequest` - 77 edges
8. `HttpResponse` - 77 edges
9. `useAcao()` - 66 edges
10. `Stmt` - 62 edges

## Surprising Connections (you probably didn't know these)
- `titulo()` --references--> `Page`  [EXTRACTED]
  e2e/specs/escalas.spec.ts → frontend-vue/src/shared/http/apiClient.ts
- `titulo()` --references--> `Page`  [EXTRACTED]
  e2e/specs/financeiro.spec.ts → frontend-vue/src/shared/http/apiClient.ts
- `item()` --references--> `Page`  [EXTRACTED]
  e2e/specs/financeiro.spec.ts → frontend-vue/src/shared/http/apiClient.ts
- `cpf()` --indirect_call--> `tamanho()`  [INFERRED]
  e2e/specs/importacao.spec.ts → frontend-vue/src/modules/importacao/use-cases/conferir.ts
- `titulo()` --references--> `Page`  [EXTRACTED]
  e2e/specs/importacao.spec.ts → frontend-vue/src/shared/http/apiClient.ts

## Import Cycles
- 1-file cycle: `backend-rust/crates/core/tests/suite/rbac.rs -> backend-rust/crates/core/tests/suite/rbac.rs`

## Communities (193 total, 2 thin omitted)

### Community 0 - "PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)"
Cohesion: 0.08
Nodes (26): App, Atendimento, chave_idempotencia(), rotas(), HandlerFuture, Option, Result, Self (+18 more)

### Community 1 - "genova-church-proposta-original.md"
Cohesion: 0.25
Nodes (7): 16. Estratégia de testes, 17. Indicadores de sucesso do MVP, 18. Decisões e pendências, 19. Definição final do MVP, 2. Público e atores, PRD — Genova Church, Sistema de Gestão e Relacionamento da Igreja

### Community 2 - "PRD — Genova Church"
Cohesion: 0.10
Nodes (21): 10.1 Estrutura `docker-compose.yml` na Raiz do Projeto, 10.2 Sequência de Execução e Quality Gates (Obrigatórios para Conclusão), 10. Ambiente Local Docker & Execução Automatizada de Testes, 1. Visão Geral do Produto e Contexto Operacional, 2. Topologia de Infraestrutura (Produção Custo Zero vs. Ambiente Local Docker), 3. Requisitos Não-Funcionais de Acessibilidade (WCAG 2.2 AA), 4.1 Autenticação, Sessão e Chave Offline (Decisões A1–A8), 4.2 LGPD e Proteção de Dados Sensíveis (Decisões F1–F6) (+13 more)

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
Nodes (75): cpf(), escopo, analisarNoWorker(), estaOnline(), importacaoRepo, retomada, tradutor, traduzir (+67 more)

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
Cohesion: 0.08
Nodes (34): QueryResult, IdentityProviderPort, ProviderError, Vec, StoredObject, Result, SimulatedMailer, affected() (+26 more)

### Community 33 - "AppState"
Cohesion: 0.06
Nodes (37): usuario, AdministracaoRepository, Autor, Consulta, createAdministracaoRepository(), Igreja, Registro, Relatorio (+29 more)

### Community 34 - "StorageError"
Cohesion: 0.17
Nodes (13): StorageError, falha(), meta(), R2ObjectStore, R2PresignedAdapter, Option, Result, Self (+5 more)

### Community 35 - "Stmt"
Cohesion: 0.07
Nodes (40): Usuario, basico, completa, AcaoSituacao, Cadastro, Consulta, Contribuicao, Convite (+32 more)

### Community 36 - "Router"
Cohesion: 0.10
Nodes (24): register(), register_dev(), register(), register(), register(), register(), register(), register() (+16 more)

### Community 37 - "AppError"
Cohesion: 0.15
Nodes (12): estado_invalido(), executar(), ResumoRotina, Result, AppError, From, Into, Self (+4 more)

### Community 38 - "mod.rs"
Cohesion: 0.14
Nodes (20): afetou(), conflito(), Escrita, item_conflitante(), ItemGravado, linhas(), Ocupacao, Candidato (+12 more)

### Community 39 - "domain.rs"
Cohesion: 0.18
Nodes (32): acao(), anonimizacao_apaga_vinculos_e_protege(), atualizacao_respeita_perfil_protegido(), atualizar(), cadastro(), cadastro_cpf_duplicado_e_falha_de_banco(), cadastro_grava_consentimento_e_nao_devolve_pii(), cadastro_recusas() (+24 more)

### Community 40 - "UuidV7Gen"
Cohesion: 0.08
Nodes (25): db, encryptedCache, outbox, ChaveIndisponivelError, Cifrado, decryptJson(), EncryptedCache, encryptJson() (+17 more)

### Community 41 - "auth.rs"
Cohesion: 0.16
Nodes (22): aceite(), convite(), convite_cria_envia_e_aceita_uma_vez(), convite_falhas(), convite_sem_link_fora_do_modo_de_desenvolvimento_e_so_admin_convida_perfis_com_acesso(), convites_desabilitados_sem_prod_cloud(), dev_auth_fora_de_dev_responde_500_sem_tocar_no_banco(), dev_auth_precedencia_e_recusas() (+14 more)

### Community 42 - "lib.rs"
Cohesion: 0.05
Nodes (79): OutboxDetalhe, OutboxItem, OutboxRequest, sincronizarEbd(), traduzir, AGORA, alunos, Ambiente (+71 more)

### Community 43 - "pipeline.rs"
Cohesion: 0.27
Nodes (17): app(), autenticacao_rbac_e_params(), chave_de_idempotencia_invalida_ou_ausente(), chave_nova_executa_e_salva_ou_libera(), chave_repetida_reutilizada_ou_em_andamento(), com_chave(), como(), eco() (+9 more)

### Community 44 - "hrana.mjs"
Cohesion: 0.06
Nodes (33): arg(), base, column(), execute(), pipeline(), waitForHealth(), main(), fakeRepo() (+25 more)

### Community 45 - "dto.rs"
Cohesion: 0.53
Nodes (5): AceitarConviteDto, CriarConviteDto, String, SolicitarLinkDto, UsuarioDev

### Community 46 - "package.json"
Cohesion: 0.40
Nodes (4): dependencies, wrangler, name, private

### Community 48 - "mod.rs"
Cohesion: 0.10
Nodes (34): alcance(), ConsultarCelulasUseCase, GerenciarCelulasUseCase, lider_invalido(), repositorio(), resolver(), ReuniaoUseCase, CelulaDetalhe (+26 more)

### Community 49 - "mod.rs"
Cohesion: 0.15
Nodes (26): Aluno, ChamadaRegistrada, classe_visivel(), ClasseComAlunos, ConsultarChamadaUseCase, DetalharClasseUseCase, FolhaChamada, ListarClassesUseCase (+18 more)

### Community 50 - "mod.rs"
Cohesion: 0.17
Nodes (18): agora(), CultosUseCase, EscalasUseCase, PacoteOffline, PacoteOfflineUseCase, pessoa_invalida(), repositorio(), resolver() (+10 more)

### Community 51 - "mod.rs"
Cohesion: 0.06
Nodes (53): DbError, DbValue, From, Option, Result, String, T, Uuid (+45 more)

### Community 52 - "mod.rs"
Cohesion: 0.06
Nodes (42): sincronizarEscalas(), admin(), anterior, candidatos, culto, item, lider(), ministerios (+34 more)

### Community 53 - "mod.rs"
Cohesion: 0.05
Nodes (75): Stmt, Aluno, Campo, Chamada, ChamadaEntrada, Classe, ClasseDetalhe, DadosChamada (+67 more)

### Community 54 - "mod.rs"
Cohesion: 0.06
Nodes (55): AtivarDeps, criar(), { polite, assertive }, AcessoContexto, useAcessoViewModel(), AtivacaoContexto, LinkContexto, LogoutContexto (+47 more)

### Community 55 - "mod.rs"
Cohesion: 0.12
Nodes (34): Anexo, Balancete, CalculoMissoesService, Compromisso, CompromissoEntrada, ConfirmacaoEntrada, DadosCompromisso, DadosEstorno (+26 more)

### Community 56 - "mod.rs"
Cohesion: 0.23
Nodes (22): codigos(), com_fundos(), corpo(), envelope_do_lote_e_validado(), enviar(), erro(), falhas_da_transacao_de_membros(), gravado() (+14 more)

### Community 57 - "mod.rs"
Cohesion: 0.26
Nodes (16): Acesso, Alcance, Contribuicao, Exportacao, MembroBasico, MembroCompleto, MembroEntrada, MembroResumo (+8 more)

### Community 60 - "celulas.rs"
Cohesion: 0.18
Nodes (15): celula(), celulas_stmt(), Gravacao, linhas(), Alcance, CelulaDetalhe, DadosReuniao, Option (+7 more)

### Community 61 - "ebd.rs"
Cohesion: 0.33
Nodes (3): bloqueado, route, { t }

### Community 62 - "escalas.rs"
Cohesion: 0.08
Nodes (36): admin(), AGORA(), celula, lider(), montar(), pessoas, reuniao, sessao() (+28 more)

### Community 63 - "financeiro.rs"
Cohesion: 0.24
Nodes (12): ConsultarComunicadosUseCase, gerencia(), hoje(), ManterComunicadoUseCase, rotina_diaria(), Comunicado, Option, Result (+4 more)

### Community 64 - "importacao.rs"
Cohesion: 0.20
Nodes (16): agora(), ConsultarEventosUseCase, gerencia(), InscricaoUseCase, ManterEventoUseCase, Evento, Option, Result (+8 more)

### Community 65 - "membros.rs"
Cohesion: 0.04
Nodes (67): { t }, lembranca, sessaoDeps, useBloqueioViewModel(), enviar(), formulario, link, route (+59 more)

### Community 66 - "mod.rs"
Cohesion: 0.06
Nodes (44): baixar(), estaOnline(), financeiroRepo, tradutor, traduzir, SaldoFundo, CATEGORIAS, COLUNAS (+36 more)

### Community 71 - "dto.rs"
Cohesion: 0.24
Nodes (24): chamada_sem_chave_turma_alheia_ou_aluno_de_fora_nao_grava(), chave_nova(), codigo(), consultar_chamada_vazia_ou_registrada(), consultas_de_chamada(), corpo_chamada(), criar_e_atualizar_classe(), detalhar_traz_alunos_e_turma_alheia_nao_existe() (+16 more)

### Community 77 - "dto.rs"
Cohesion: 0.16
Nodes (14): Celula, csv(), escapar(), folha(), xlsx(), mesAnterior(), CABECALHO, campoArquivo() (+6 more)

### Community 79 - "dto.rs"
Cohesion: 0.24
Nodes (17): converter_request(), converter_response(), dev_auth(), escolher_storage(), fetch(), montar_estado(), Option, Rc (+9 more)

### Community 82 - "devDependencies"
Cohesion: 0.05
Nodes (42): dependencies, papaparse, read-excel-file, vue, vue-i18n, vue-router, devDependencies, eslint (+34 more)

### Community 83 - "useAcesso.viewmodel.ts"
Cohesion: 0.20
Nodes (16): chamar(), lww_por_campo_e_por_presenca_em_uma_unica_chamada(), marcado(), matriculas_classes_e_pacote_offline(), oferta_pendente_atualiza_zera_e_confirmada_nao_muda(), presenca(), presente(), reenvio_com_a_mesma_chave_nao_duplica() (+8 more)

### Community 84 - "hrana.rs"
Cohesion: 0.23
Nodes (17): TransportError, batch_devolve_um_resultado_por_statement(), batch_ok(), db(), erro_de_statement(), execute_ok(), falhas_de_transporte_viram_indisponivel(), ok() (+9 more)

### Community 85 - "sessao.rs"
Cohesion: 0.09
Nodes (34): AceitarConviteUseCase, AcessoIniciado, CriarConviteUseCase, novo_token(), DateTime, Result, String, Utc (+26 more)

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
Cohesion: 0.07
Nodes (31): barra, contraste, gaveta, itens, nome, online, perfil, route (+23 more)

### Community 90 - "session.ts"
Cohesion: 0.06
Nodes (46): ativarDeps, AuthRepository, createAuthRepository(), SessaoDto, UsuarioDev, ativarConta(), ResultadoAtivacao, tokenDoEndereco() (+38 more)

### Community 91 - "Inicio.page.vue"
Cohesion: 0.06
Nodes (45): ComunicadoEntrada, DadosComunicado, extensao_da_imagem(), ImagemEntrada, preenchido(), prefixo_imagens(), Option, Result (+37 more)

### Community 92 - "helpers.spec.ts"
Cohesion: 0.19
Nodes (12): Assinado, chave_valida(), content_type_valido(), decode_hex(), LocalDiskStorageAdapter, Option, Rc, Result (+4 more)

### Community 93 - "components.spec.ts"
Cohesion: 0.07
Nodes (30): comunicado, Comunicado, ComunicadosRepository, createComunicadosRepository(), DadosComunicado, SituacaoComunicado, dadosDe(), FormularioComunicado (+22 more)

### Community 94 - "HttpRequest"
Cohesion: 0.06
Nodes (52): AGORA(), balancete(), compromisso, fakeRepo(), fechamento, fundos, lancamento, montar() (+44 more)

### Community 95 - "main.ts"
Cohesion: 0.30
Nodes (20): anonimizacao_preserva_historico(), auditorias(), cadastrar(), cadastro_cpf_unico_por_igreja_e_busca_literal(), como(), consultar(), corpo(), escopos_de_celula_e_equipe() (+12 more)

### Community 96 - "AppIcon.vue"
Cohesion: 0.22
Nodes (20): alterar_substituir_e_remover_item(), candidatos_marcam_quem_esta_ocupado(), codigo(), conflitado(), consulta_de_cultos(), criar_atualizar_e_excluir_culto(), enviar(), equipe_usa_a_propria_tabela() (+12 more)

### Community 97 - "Bloqueado.page.vue"
Cohesion: 0.09
Nodes (38): Row, Into, Rc, Self, Vec, row(), contagem(), existe() (+30 more)

### Community 98 - "module.ts"
Cohesion: 0.33
Nodes (5): 1. Anotações do dono (2026-12-13), 2. Decisões fechadas, 3. Recorte (provisório), 4. Pendências, PRD — Genova Church

### Community 99 - "RequestContext"
Cohesion: 0.15
Nodes (27): acesso(), alcance(), alvo_de_desligamento(), alvo_editavel(), AnonimizarMembroUseCase, AtualizarMembroUseCase, CadastrarMembroUseCase, DetalharMembroUseCase (+19 more)

### Community 100 - "routes.rs"
Cohesion: 0.21
Nodes (23): alterar(), atualizar(), candidatos(), criar(), desvincular(), escalar(), escalas(), excluir() (+15 more)

### Community 101 - "carregar-sessao.ts"
Cohesion: 0.15
Nodes (23): MembroRepository, anonimizacao(), auditar(), basico(), completo(), filtro_alcance(), filtro_lista(), gravar_nascimento() (+15 more)

### Community 102 - "Perfil"
Cohesion: 0.27
Nodes (7): Escopo, Perfil, Permissao, PermissaoPolicy, Option, Self, Vec

### Community 103 - "App"
Cohesion: 0.10
Nodes (35): evento, DadosEvento, civil(), dataPorExtenso(), Dia, diaDe(), diaEMes(), eventosDoDia() (+27 more)

### Community 104 - "local_storage.rs"
Cohesion: 0.17
Nodes (19): aceitar_convite(), cookie(), criar_convite(), dev_usuarios(), encerrar_sessoes(), logout(), me(), HandlerFuture (+11 more)

### Community 105 - "test.ts"
Cohesion: 0.15
Nodes (13): lerArmazenamento(), prontoParaOffline(), titulo(), figura(), aluno(), ALUNOS, criadas, criarTurma() (+5 more)

### Community 106 - "package.json"
Cohesion: 0.20
Nodes (9): devDependencies, @axe-core/playwright, @playwright/test, @types/node, name, private, scripts, test (+1 more)

### Community 107 - "Drawer.vue"
Cohesion: 0.26
Nodes (15): celula_e_reuniao_validam_campos(), codigo(), corpo_celula(), corpo_reuniao(), detalhe(), enviar(), lider_ve_somente_as_suas_celulas(), linha_inesperada_do_banco_e_erro_interno() (+7 more)

### Community 108 - "executar"
Cohesion: 0.44
Nodes (14): bloqueia_sobreposicao_aceita_adjacente_e_protege_o_culto(), chamar(), culto(), escalacoes_concorrentes_gravam_somente_uma(), escalar(), id_de(), lider_gere_somente_o_proprio_ministerio(), Igreja (+6 more)

### Community 109 - "auth_it.rs"
Cohesion: 0.08
Nodes (28): celulaId, { t }, vm, emit, { itens, enviando, descartando, carregar, enviar, confirmarDescarte, encerrar }, { t, te }, ebdDeps, tradutor (+20 more)

### Community 110 - "App.vue"
Cohesion: 0.29
Nodes (3): Igreja, Option, Uuid

### Community 111 - "sair.ts"
Cohesion: 0.20
Nodes (17): autores(), gravar_igreja(), historico(), igreja(), invalido(), ManterUsuarioUseCase, protegida(), Relatorio (+9 more)

### Community 112 - "Tabs.vue"
Cohesion: 0.23
Nodes (8): LogEvent, LogLevel, Option, String, Uuid, TelemetryLogger, WorkersLogsLogger, Storage

### Community 113 - ".header"
Cohesion: 0.23
Nodes (8): capturar(), evidencias(), Fixtures, pasta(), Perfil, test, MENU, MODULOS

### Community 114 - "mod.rs"
Cohesion: 0.27
Nodes (13): contagens(), corpo(), enviar(), erro(), membro(), membros_em_lote_atomico_idempotente_e_sem_cpf_repetido(), Igreja, Option (+5 more)

### Community 120 - "local_storage.rs"
Cohesion: 0.06
Nodes (38): id, valor, encerrarDeps, { t }, celulasRepo, tradutor, traduzir, DIAS (+30 more)

### Community 121 - "QueryResult"
Cohesion: 0.16
Nodes (16): AtualizarPerfilUseCase, DefinirFamiliaUseCase, FamiliaEntrada, listar_familias(), ObterPerfilUseCase, repositorio(), BTreeMap, Option (+8 more)

### Community 122 - "platform.rs"
Cohesion: 0.10
Nodes (13): parse_utc(), Option, Self, seq_ids(), competencia_usa_sao_paulo(), instante(), DateTime, Utc (+5 more)

### Community 123 - "domain.rs"
Cohesion: 0.22
Nodes (21): campos(), criacao_grava_rascunho_ou_publicado_com_auditoria(), dados_invalidos_indicam_o_campo(), detalhe_traz_url_da_imagem_e_oculta_o_que_nao_pode_ser_visto(), edicao_mantem_a_data_do_publicado(), enviar(), get(), guardar() (+13 more)

### Community 124 - "rbac.rs"
Cohesion: 0.11
Nodes (24): agora(), BaixarComprovanteUseCase, comprovante_invalido(), ConfirmarOfertaEbdUseCase, ConsultarFinanceiroUseCase, CriarLancamentoUseCase, EstornarLancamentoUseCase, FecharMesUseCase (+16 more)

### Community 125 - "UuidV7Gen"
Cohesion: 0.19
Nodes (19): bloquear(), consulta(), desbloquear(), id_de(), listar(), listar_autores(), listar_historico(), mudar_perfil() (+11 more)

### Community 126 - "Tabs.vue"
Cohesion: 0.25
Nodes (5): criados, diaLivre(), emDias(), HEADERS, titulo()

### Community 127 - "ClockPort"
Cohesion: 0.32
Nodes (5): convite_de_uso_unico(), cookie(), me(), String, sessao_chave_offline_e_logout()

### Community 128 - "FormField.vue"
Cohesion: 0.32
Nodes (15): acoes_sobre_usuarios_sao_protegidas_e_auditadas(), codigo(), com(), configuracoes_da_igreja(), convite_registra_o_membro_convidado(), enviar(), falha_no_historico_nao_desfaz_a_resposta(), get() (+7 more)

### Community 129 - "DataTable.vue"
Cohesion: 0.03
Nodes (70): { t }, createEventosRepository(), {
  evento,
  carregando,
  confirmandoCancelamento,
  gerencia,
  aberto,
  ocupado,
  erro,
  carregar,
  inscrever,
  desinscrever,
  publicar,
  cancelar,
}, linhas, route, { t, te }, { form, estado, carregando, pronto, salvando, erro, erros, carregar, salvar }, formulario (+62 more)

### Community 130 - "SkipLink.vue"
Cohesion: 0.22
Nodes (9): 1. Fundação e acesso, 2. Membros e LGPD, 3. EBD, 4. Escalas, 5. Células, 6. Financeiro e missões, 7. Importação de legado, Evidências do MVP (PRD v11.0, Fases 1 a 6) (+1 more)

### Community 131 - "parse_utc"
Cohesion: 0.20
Nodes (10): Como executar, Estrutura, Genova Church, O que falta, Perfis de desenvolvimento, Portas, Regras, Stack (+2 more)

### Community 132 - "financeiro.rs"
Cohesion: 0.25
Nodes (21): balancete_consolida_fundos_missoes_e_fechamento(), campo(), codigo(), compromissos_criar_e_atualizar(), comprovante_url_anexo_e_download(), confirmacao_da_oferta(), dominio_valida_entradas_e_calcula_o_repasse(), enviar() (+13 more)

### Community 133 - "mod.rs"
Cohesion: 0.22
Nodes (12): db(), db_em(), migrate(), migrated(), ReqwestTransport, Rc, Result, Self (+4 more)

### Community 134 - "OutboxQueue"
Cohesion: 0.29
Nodes (5): enviar(), requisicao(), upload(), upload_e_download_por_url_assinada(), url_de_envio_ainda_valida_nao_sobrescreve_o_arquivo()

### Community 135 - "lib.rs"
Cohesion: 0.29
Nodes (4): HranaDb, Self, String, T

### Community 136 - "financeiro_it.rs"
Cohesion: 0.30
Nodes (17): Method, admin(), assinada(), balancete(), chamar(), comprovante_por_url_assinada_e_limpeza_de_orfaos(), corpo(), Fundos (+9 more)

### Community 137 - "routes.rs"
Cohesion: 0.27
Nodes (16): adicionar(), atualizar(), consulta(), corrigir(), criar(), detalhar(), id_do_caminho(), listar() (+8 more)

### Community 138 - "useEscalas.viewmodel.ts"
Cohesion: 0.05
Nodes (94): DbPort, comemoracao(), DadosIgreja, IgrejaEntrada, Option, Result, Self, String (+86 more)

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
Cohesion: 0.23
Nodes (9): stmt_membro(), criar(), erro(), idempotencia_executa_uma_vez(), lancamentos_sao_imutaveis_e_respeitam_o_fechamento(), restricoes_de_integridade(), HandlerFuture, Igreja (+1 more)

### Community 144 - ".validar"
Cohesion: 0.49
Nodes (9): bloqueio_impede_o_acesso_e_o_ultimo_admin_fica_protegido(), enviar(), get(), paineis_relatorios_e_configuracoes_usam_dados_reais(), post(), Igreja, Option, Uuid (+1 more)

### Community 145 - "registry.ts"
Cohesion: 0.18
Nodes (11): Comandos, Convenções, Fluxo de especificação, Genova Church — Instruções para Agentes de IA, Módulos, Permissões, PRD vigente, Propósito (+3 more)

### Community 146 - "coluna"
Cohesion: 0.40
Nodes (5): 7.1. Objetivo, 7.2. Painel inicial, 7.3. Perfil, 7.4. Critérios de aceite, 7. Portal do membro

### Community 147 - "mod.rs"
Cohesion: 0.31
Nodes (7): marca(), criados, criarGrupo(), grupo(), HEADERS, daqui(), irParaOMesDe()

### Community 148 - "createApiClient"
Cohesion: 0.60
Nodes (4): gate(), MSYS_NO_PATHCONV, quality-gates.sh script, tools()

### Community 149 - "App.vue"
Cohesion: 0.40
Nodes (4): Falhas encontradas antes da execução verde, Fora dos gates, Gates, Quality gates

### Community 150 - "6. Regras de Negócio e Domínio"
Cohesion: 0.39
Nodes (6): AppConfig, DevAuthConfig, Option, Rc, String, Uuid

### Community 151 - "8. Modelagem Estrita de Banco de Dados (Turso / libSQL)"
Cohesion: 0.26
Nodes (18): Fakes, transacoes(), campo_proibido_responde_403_sem_gravar(), codigo(), com_alvo(), definir(), edicao_propria_grava_os_tres_campos_e_audita(), edicao_propria_invalida_ou_sem_banco() (+10 more)

### Community 152 - "lib.rs"
Cohesion: 0.36
Nodes (7): FileStoragePort, ObjectMeta, ObjectStorePort, PresignedUrl, DateTime, String, Utc

### Community 153 - "MembroFicha.page.vue"
Cohesion: 0.08
Nodes (24): i18n, messages, registry, createAppRouter(), registrarServiceWorker(), app, router, Destino (+16 more)

### Community 154 - "mod.rs"
Cohesion: 0.71
Nodes (6): aniversariantes_do_mes_com_idade(), get(), painel_administrativo_traz_contadores_e_tarefas(), painel_do_membro_junta_eventos_inscricoes_e_avisos(), pedir(), preparar()

### Community 155 - "ADDED Requirements"
Cohesion: 0.18
Nodes (10): ADDED Requirements, Requirement: Auditoria, Requirement: Configurações, Requirement: Relatórios, Requirement: Usuários e permissões, Scenario: Bloqueio, Scenario: Contribuições, Scenario: Registro (+2 more)

### Community 156 - "EncryptedCache"
Cohesion: 0.24
Nodes (10): atualizar(), definir_familia(), familias(), obter(), PerfilDto, register(), HandlerFuture, Option (+2 more)

### Community 157 - "ADDED Requirements"
Cohesion: 0.20
Nodes (9): ADDED Requirements, Requirement: Campos de senha desabilitados, Requirement: Primeiro acesso por convite, Requirement: Tela de entrada sem senha, Scenario: Ambiente local, Scenario: Campo visível, Scenario: Convite expirado ou usado, Scenario: Convite válido (+1 more)

### Community 158 - "ADDED Requirements"
Cohesion: 0.20
Nodes (9): ADDED Requirements, Requirement: Agenda, Requirement: Gestão de eventos, Requirement: Minhas inscrições, Scenario: Cancelamento, Scenario: Data inválida, Scenario: Evento cancelado ou encerrado, Scenario: Inscrição repetida (+1 more)

### Community 159 - "apiError.ts"
Cohesion: 0.22
Nodes (11): perfil, createPerfilRepository(), DadosPerfil, MeuPerfil, PerfilRepository, dadosDe(), formularioDe(), FormularioPerfil (+3 more)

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
Cohesion: 0.49
Nodes (10): definir(), edicao_propria_e_auditada_e_nao_muda_o_perfil(), enviar(), familia_agrupa_pessoas_e_some_quando_fica_vazia(), get(), nascimento_acompanha_cadastro_e_atualizacao(), Igreja, Option (+2 more)

### Community 165 - "Design: telas-design"
Cohesion: 0.09
Nodes (22): Acesso, Ambiente, Ambiente, Auditoria, Cobertura das telas, Comunicados, Context & Constraints, Contracts & Data Model (+14 more)

### Community 166 - "Proposal: telas-design"
Cohesion: 0.29
Nodes (6): Capabilities & Impact, Out of Scope, Proposal: telas-design, Success Criteria, What Changes, Why

### Community 167 - "NavList.vue"
Cohesion: 0.25
Nodes (11): Paginacao, BTreeMap, chamar(), corpo_celula(), corpo_reuniao(), id_de(), lider_participantes_e_reunioes(), Igreja (+3 more)

### Community 168 - "PRD — Genova Church: telas do design"
Cohesion: 0.22
Nodes (9): 1. Resumo, 2. Escopo, 3. Regras, 4. Specs, 5. Entregue, 6.1 Sem mockup (construídas no padrão visual), 6.2 Não definidos (sugestões; não implementados), 6. Telas e fluxos sem mockup / não definidos (+1 more)

### Community 169 - "useHighContrast.ts"
Cohesion: 0.23
Nodes (18): atualizar(), cancelar(), criar(), desinscrever(), do_mes(), dto(), EventoDto, id_de() (+10 more)

### Community 170 - "4. Segurança, Autenticação, Sessão e LGPD"
Cohesion: 0.29
Nodes (7): 1. Acesso, 2. Perfil e família, 3. Comunicados, 4. Eventos, 5. Painel, 6. Administração, Evidências das telas do design (PRD v11.1.0)

### Community 172 - "OutboxQueue"
Cohesion: 0.47
Nodes (5): administracao(), do_mes(), membro(), register(), HandlerFuture

### Community 173 - "comunicados.rs"
Cohesion: 0.47
Nodes (5): aplica_uma_vez_e_desfaz_migration_com_erro(), coluna(), esvaziar(), String, Vec

### Community 174 - "routes.rs"
Cohesion: 0.24
Nodes (16): atualizar(), ComunicadoDto, criar(), dto(), id_de(), listar(), obter(), publicar() (+8 more)

### Community 175 - "eventos.rs"
Cohesion: 0.28
Nodes (16): agenda_do_mes_atual_esconde_rascunho_e_total_do_membro(), campos(), codigo(), com(), criacao_valida_datas_e_audita(), detalhe_e_404_para_o_que_nao_existe(), edicao_publicacao_e_cancelamento_respeitam_o_estado(), enviar() (+8 more)

### Community 177 - "hoje_sao_paulo"
Cohesion: 0.15
Nodes (22): administrativo(), Aniversariante, aniversariantes(), do_membro(), inicio_da_semana(), PainelMembro, Comunicado, Option (+14 more)

### Community 178 - ".validar"
Cohesion: 0.24
Nodes (13): DadosMembro, data_nascimento_valida(), Filtro, opcional(), DateTime, Option, Perfil, Result (+5 more)

### Community 179 - "useInicio.viewmodel.ts"
Cohesion: 0.50
Nodes (4): Ficha, MembroBasico, Vinculos, Box

### Community 180 - "MembroItem"
Cohesion: 0.20
Nodes (9): FichaCompletaDto, MembroDto, MembroItem, MembroBasico, Option, Self, String, Vinculos (+1 more)

### Community 181 - "FixedClock"
Cohesion: 0.12
Nodes (13): Rc, Uuid, UuidV7Gen, ClockPort, IdPort, RandomPort, DateTime, Utc (+5 more)

### Community 182 - "data_iso_valida"
Cohesion: 0.33
Nodes (8): DadosEvento, data_hora_valida(), EventoEntrada, limites_do_mes(), Option, Result, Self, String

### Community 183 - "EbdRepository"
Cohesion: 0.50
Nodes (4): Falhas encontradas antes da execução verde, Fora dos gates, Gates, Quality gates

### Community 184 - "Inicio.page.vue"
Cohesion: 0.09
Nodes (37): { t }, contadores, props, { t }, tarefas, cartoes, outros, props (+29 more)

### Community 185 - "enviar"
Cohesion: 0.47
Nodes (9): criar(), enviar(), listar(), membro_ve_somente_o_publicado_e_vigente(), Igreja, Option, String, Uuid (+1 more)

### Community 186 - "enviar"
Cohesion: 0.44
Nodes (9): agenda_inscricoes_e_cancelamento(), criar(), enviar(), get(), Igreja, Option, String, Uuid (+1 more)

### Community 187 - ".post_json"
Cohesion: 0.43
Nodes (5): HttpTransport, enviar(), FetchTransport, Result, String

### Community 188 - "parse_utc"
Cohesion: 0.67
Nodes (3): cadastrar(), cpfFicticio(), titulo()

## Knowledge Gaps
- **875 isolated node(s):** `EbdRepository`, `ResultadoLote`, `name`, `private`, `wrangler` (+870 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppError` connect `AppError` to `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)`, `routes.rs`, `useEscalas.viewmodel.ts`, `routes.rs`, `routes.rs`, `StorageError`, `mod.rs`, `useHighContrast.ts`, `routes.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `mod.rs`, `hoje_sao_paulo`, `.validar`, `mod.rs`, `data_iso_valida`, `mod.rs`, `celulas.rs`, `financeiro.rs`, `importacao.rs`, `sessao.rs`, `value_objects.rs`, `Router`, `Inicio.page.vue`, `RequestContext`, `routes.rs`, `carregar-sessao.ts`, `local_storage.rs`, `sair.ts`, `QueryResult`, `rbac.rs`, `UuidV7Gen`?**
  _High betweenness centrality (0.232) - this node is a cross-community bridge._
- **Why does `AppState` connect `RequestContext` to `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)`, `useEscalas.viewmodel.ts`, `6. Regras de Negócio e Domínio`, `8. Modelagem Estrita de Banco de Dados (Turso / libSQL)`, `lib.rs`, `Router`, `AppError`, `mod.rs`, `mod.rs`, `mod.rs`, `hoje_sao_paulo`, `mod.rs`, `FixedClock`, `financeiro.rs`, `importacao.rs`, `dto.rs`, `sessao.rs`, `value_objects.rs`, `Router`, `helpers.spec.ts`, `local_storage.rs`, `App.vue`, `sair.ts`, `Tabs.vue`, `QueryResult`, `rbac.rs`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._
- **Why does `Page` connect `test.ts` to `AppState`, `DataTable.vue`, `Stmt`, `lib.rs`, `dto.rs`, `EscalasRepository`, `.header`, `mod.rs`, `mod.rs`, `mod.rs`, `escalas.rs`, `HttpRequest`, `parse_utc`, `components.spec.ts`, `Tabs.vue`?**
  _High betweenness centrality (0.057) - this node is a cross-community bridge._
- **What connects `EbdRepository`, `ResultadoLote`, `name` to the rest of the system?**
  _875 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)` be split into smaller, more focused modules?**
  _Cohesion score 0.07993966817496229 - nodes in this community are weakly interconnected._
- **Should `PRD — Genova Church` be split into smaller, more focused modules?**
  _Cohesion score 0.09523809523809523 - nodes in this community are weakly interconnected._
- **Should `Genova Church — Instruções para Agentes de IA` be split into smaller, more focused modules?**
  _Cohesion score 0.05263157894736842 - nodes in this community are weakly interconnected._
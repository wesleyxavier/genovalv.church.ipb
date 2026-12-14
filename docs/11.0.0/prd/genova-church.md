# PRD v11.0 — Sistema de Gestão Eclesiástica (~300 Membros)

**Status:** Aprovado para Execução Local (MVP Completo via Docker)  
**Data:** 14 de Dezembro de 2026  
**Escopo de Entrega Imediata:** Fases 1 a 6 (100% funcional localmente via `docker compose`, com `dev-auth`, `sqld`, `wrangler dev`, storage local compatível com R2 e suíte completa de testes automatizados). Fase 7 (Cutover de Nuvem / Auth0 / R2 / Backup) isolada por interfaces e feature flags para o momento do deploy.

> **Versão vigente:** este PRD somado ao [PRD v11.1.0](../../11.1.0/prd/feature-telas-design.md), que acrescenta as telas do design.

---

## 1. Visão Geral do Produto e Contexto Operacional

* **Objetivo:** Fornecer uma plataforma web leve, rápida, acessível (WCAG 2.2 AA) e segura para a gestão integral de uma comunidade eclesiástica de aproximadamente 300 membros (Membros & LGPD, Escola Bíblica Dominical - EBD, Células, Escalas de Culto, Financeiro & Repasses Missionários e Importação de Legado), projetada para operar com **custo US$ 0/mês** em nuvem e **100% reprodutível localmente via Docker**.
* **Topologia de Mesma Origem (Zero CORS / Zero Cookie Cross-Site):**
  * O Frontend (SPA Vue.js 3 compilado) é servido diretamente pelo próprio Cloudflare Worker como **Static Assets** gratuitos e ilimitados, na mesma origem da API (`/api/*`).
  * Elimina necessidade de CORS, evita bloqueios de cookies entre domínios e permite `Set-Cookie: __Host-session=...; HttpOnly; Secure; SameSite=Strict; Path=/`.
* **Modo de Operação Híbrido (Online-First + Offline Restrito):**
  * **Online (Padrão):** Membros, Financeiro, Células, Relatórios e Importação operam 100% online.
  * **Offline Restrito (Domingos / Cultos):** Apenas **Chamada da EBD** (mutação) e **Consulta de Escalas** (leitura em cache) funcionam offline via PWA + IndexedDB cifrado + fila Outbox com `Idempotency-Key` gerada no cliente antes do enfileiramento.
  * Conflitos na sincronização da EBD são resolvidos por *Last-Write-Wins* (LWW) por campo (`updated_at` UTC). O módulo Financeiro bloqueia mutações quando offline.
* **Internacionalização (i18n) Desacoplada:**
  * **Backend (Rust):** Retorna exclusivamente códigos semânticos estruturados (`{ "code": "ERR_...", "params": {...} }`), nunca strings humanas acopladas a idioma.
  * **Frontend (Vue.js 3 + `vue-i18n`):** Dicionários locais (`pt-BR.json` padrão, extensível para `en` e `es`) traduzem toda a UI, mensagens de erro da API e atributos ARIA (`aria-label`, `aria-live`, `document.title`).

---

## 2. Topologia de Infraestrutura (Produção Custo Zero vs. Ambiente Local Docker)

| Camada / Serviço | Ambiente Local (Docker Compose) | Produção (Cloudflare / Custo US$ 0) | Limites e Regras Técnicas |
| :--- | :--- | :--- | :--- |
| **Runtime & SPA** | `wrangler dev` (servindo `frontend-vue/dist` + Worker Rust WASM na porta `8787`) | Cloudflare Workers (`wasm32-unknown-unknown`) + Static Assets | Limite Free: **10 ms de CPU/req** (espera de rede não conta), 128 MB RAM, **50 subrequests/req**, 100k req/dia. |
| **Banco Primário** | Container `ghcr.io/tursodatabase/libsql-server:latest` (`sqld` na porta `8080`) | Turso Cloud (`libSQL` via protocolo HTTP Hrana) | Sem crate `libsql` nativo em `wasm32`: usar client HTTP fino sobre `fetch` (`DbPort`) agrupando queries em **batch/pipeline**. |
| **Storage de Anexos** | Volume Docker `./.docker-data/storage` servido por mock HTTP S3-compatible / Worker local (`LocalDiskStorageAdapter`) | Cloudflare R2 (10 GB grátis, egress zero) | Upload e download diretos via **Presigned URLs** (assinatura HMAC-SHA256 via Web Crypto API, validade 5 min), sem stream passar pelo Worker. |
| **Autenticação** | Feature flag de compilação `dev-auth` (injeta `RequestContext` via env `DEV_AUTH_PROFILE` e `DEV_AUTH_USER_ID`) | Auth0 Free (Google OAuth + Magic Link Passwordless) + SMTP gratuito (Brevo/Resend/Gmail App Password) | **Zero hash de senha no Worker** (evita estourar 10 ms de CPU). Sessão interna de 30 min no Turso com renovação silenciosa. Worker recusa subir se `dev-auth` estiver ativo em `APP_ENV=prod`. |
| **Observabilidade** | Stdout estruturado JSON (Docker logs) | Cloudflare Workers Logs nativo (retirado Datadog por falta de free tier contínuo) | Trait `TelemetryLogger` no backend; proibição estrita de logar PII (apenas IDs). |
| **Backup & Manutenção** | Scripts CLI testáveis localmente | GitHub Actions Cron diário (`turso db dump` + compressão `.gz` + cifra `age` → Google Drive) + `rclone` semanal do R2 + Worker Cron Trigger diário | Cron diário limpa `idempotency_keys` expiradas, sessões órfãs, arquivos sem registro no R2 (>24h) e anonimiza ex-membros vencidos. |

---

## 3. Requisitos Não-Funcionais de Acessibilidade (WCAG 2.2 AA)

A aplicação deve ser 100% operável por pessoas cegas, com baixa visão ou limitações motoras (NVDA, JAWS, VoiceOver, TalkBack):

1. **Semântica HTML Estrita:** Uso obrigatório de landmarks nativos (`<header>`, `<nav>`, `<main>`, `<section>`, `<footer>`), tabelas reais (`<table>`, `<thead>`, `<th scope="col">`) e botões nativos (`<button>`). Proibido simular controles interativos com `<div>` ou `<span>`.
2. **Navegação 100% por Teclado:**
   * `SkipLink.vue` ("Pular para o conteúdo principal") como primeiro elemento focável.
   * Indicador `:focus-visible` de alto contraste em todos os controles interativos.
   * `useFocusTrap.ts` obrigatório em modais e drawers, fechamento via `Esc` e devolução automática do foco ao elemento acionador.
   * `useRouteFocus.ts` movendo o foco para o `<h1>` da nova página e atualizando `document.title` traduzido na troca de rotas.
3. **Anúncios Dinâmicos (`aria-live`):** Componente global `<LiveAnnouncer/>` controlado via `useAnnouncer()`, anunciando confirmações (`aria-live="polite"`) e erros (`aria-live="assertive"`).
4. **Formulários Acessíveis:** Todo `<input>` e `<select>` encapsulado em `FormField.vue` com `<label for="...">`, `aria-required`, `aria-invalid` e erro vinculado via `aria-describedby`, movendo o foco para o primeiro campo inválido ao submeter.
5. **Contraste e Alvos de Toque:** Contraste mínimo de 4.5:1 (com tema opcional de Alto Contraste), área mínima de toque de `44x44 px` (WCAG 2.5.5) em todos os botões de ação/chamada e respeito a `@media (prefers-reduced-motion: reduce)`.

---

## 4. Segurança, Autenticação, Sessão e LGPD

### 4.1 Autenticação, Sessão e Chave Offline (Decisões A1–A8)
* **Modo Desenvolvimento (`dev-auth`):**
  * Ativado exclusivamente via Cargo feature `dev-auth` e `APP_ENV=dev`.
  * Lê cabeçalhos opcionais `X-Dev-Profile` / `X-Dev-User-Id` (útil para testes E2E trocarem de perfil sem reiniciar o container) ou usa as variáveis de ambiente `DEV_AUTH_PROFILE` e `DEV_AUTH_USER_ID`.
  * **Trava de Segurança:** No `#[event(fetch)]`, se `cfg!(feature = "dev-auth")` estiver compilado e `APP_ENV != "dev"`, o Worker aborta imediatamente com HTTP `500`.
* **Modo Produção (Auth0 + Convite Próprio):**
  * Convite de primeiro acesso gerado pelo próprio sistema: token criptográfico aleatório de 32 bytes enviado por SMTP próprio; o Turso armazena apenas o `SHA-256` do token e `expires_at` (24h).
  * Login via Auth0 (Google OAuth ou Magic Link por e-mail). O Worker valida o JWT do Auth0 via JWKS em cache, cria uma sessão na tabela `sessoes` (validade deslizante de 30 minutos para renovação silenciosa, tempo máximo do aparelho de 7 dias) e emite o cookie `__Host-session`.
  * **Chave do IndexedDB (`A6`):** No login, o backend gera uma chave simétrica aleatória de 256 bits (`indexeddb_key_b64`) e a salva na tabela `sessoes`. Ao recarregar a página (F5), o frontend consulta `GET /api/auth/me` com o cookie e recebe a chave em memória (`extractable: false` no Web Crypto). No logout, o registro da sessão é deletado no Turso, revogando o acesso e destruindo a chave imediatamente.
  * **Limpeza Transacional de Sessões (`B7`):** Todo login executa `DELETE FROM sessoes WHERE user_id = ? AND expires_at <= ?` dentro da mesma transação batch. Toda validação de sessão filtra `WHERE id = ? AND expires_at > ?`.
  * **Proteção da Outbox no Logout (`G4`):** Se houver itens pendentes na Outbox do IndexedDB, o botão de logout bloqueia a ação, exibe aviso acessível e tenta sincronizar antes de encerrar a sessão.

### 4.2 LGPD e Proteção de Dados Sensíveis (Decisões F1–F6)
* **Consentimento Explícito (`F1`):** Registro obrigatório de `consentimento_lgpd_versao` e `consentimento_lgpd_em` (UTC) no cadastro do membro.
* **Anonimização sem Quebra de Integridade (`F2`):** Ao excluir/anonimizar um ex-membro, mantém-se o `id` (UUID v7) para preservar histórico de atas, chamadas e lançamentos financeiros, mas sobrescreve-se `nome_completo = 'Membro Anonimizado'`, `nome_exibicao = 'Anonimizado'`, `cpf = NULL`, `telefone = NULL`, `email = NULL`, `ativo = 0`, `anonimizado_em = <UTC>`.
* **Auditoria de Leitura de Dados Sensíveis (`F3`):** Qualquer requisição que retorne `cpf` ou `telefone` descriptografados/completos (ex.: abertura da ficha detalhada do membro por Admin ou Secretaria) grava um registro na tabela `auditoria_acesso_dados` (`actor_user_id`, `target_membro_id`, `campos_acessados`, `trace_id`, `created_at`).
* **Exportação do Titular (`F4`):** Endpoint `GET /api/membros/{id}/exportacao-lgpd` consolidando todos os dados cadastrais, histórico de presença e contribuições do membro para geração de PDF no navegador.
* **Zero PII em Logs (`F5`):** Middlewares e `TelemetryLogger` logam apenas UUIDs, códigos de erro e `trace_id`. Nomes, CPFs, e-mails e telefones nunca são emitidos em logs.
* **Retenção Configurável (`F6`):** Campo `retencao_ate` (UTC) preenchido automaticamente na inativação (padrão: +730 dias para ex-membros, +180 dias para visitantes) para anonimização automática pelo Cron Trigger diário.

---

## 5. Matriz de Permissões RBAC (Decisão D5)

Isolamento preparado para multi-tenancy futuro (`church_id` obrigatório em todas as tabelas e cláusulas `WHERE`, com constante `DEFAULT_CHURCH_ID` no MVP single-tenant - Decisão `D1`).

| Módulo / Ação | Admin | Secretaria | Tesouraria | ProfessorEBD | LiderCelula | LiderMinisterio | Membro |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Membros: Listar / Buscar (Dados Básicos)** | Global | Global | Global | Sua Turma | Sua Célula | Sua Equipe | Próprio |
| **Membros: Ver CPF / Telefone (Gera Auditoria)** | Global | Global | Negado | Negado | Negado | Negado | Próprio |
| **Membros: Criar / Editar / Anonimizar / Exportar LGPD** | Global | Global | Negado | Negado | Negado | Negado | Exportar Próprio |
| **EBD: Criar / Editar Classes e Matrículas** | Global | Global | Negado | Negado | Negado | Negado | Negado |
| **EBD: Registrar / Atualizar Chamada (Online & Offline)** | Global | Global | Negado | Sua Turma | Negado | Negado | Negado |
| **Células: Criar / Editar Células** | Global | Global | Negado | Negado | Negado | Negado | Negado |
| **Células: Registrar Reunião Semanal** | Global | Global | Negado | Negado | Sua Célula | Negado | Negado |
| **Escalas: Criar / Editar Escalas e Substituições** | Global | Global | Negado | Negado | Negado | Seu Min. | Negado |
| **Escalas: Consultar Escalas (Online & Offline)** | Global | Global | Global | Global | Global | Global | Global |
| **Financeiro: Lançar Entrada/Saída, Estornar, Anexar** | Global | Negado | Global | Negado | Negado | Negado | Negado |
| **Financeiro: Confirmar Oferta de Classe EBD** | Global | Negado | Global | Negado | Negado | Negado | Negado |
| **Financeiro: Fechar Mês / Configurar Missões** | Global | Negado | Global | Negado | Negado | Negado | Negado |
| **Financeiro: Ver Resumo Consolidado / Balancete** | Global | Global | Global | Negado | Negado | Negado | Negado |
| **Importação de Legado (CSV / XLSX)** | Global | Membros | Saldos | Negado | Negado | Negado | Negado |

---

## 6. Regras de Negócio e Domínio

### 6.1 Dinheiro e Datas (Decisões D2, D3, D4)
* **Dinheiro:** Armazenado exclusivamente como `INTEGER` em centavos no SQLite (`valor_centavos > 0`). Trafegado no JSON da API como número inteiro em centavos (`valor_centavos: 15000` = R$ 150,00) e formatado para exibição (`Intl.NumberFormat('pt-BR', ...)`) apenas na camada de apresentação do Frontend.
* **Datas e Fuso Horário:** Toda persistência é em **UTC ISO-8601** (`2026-12-14T07:30:00Z`). Regras de competência financeira (`YYYY-MM`), fechamento mensal e datas de culto/EBD são calculadas convertendo o instante para `America/Sao_Paulo` (`UTC-3`).

### 6.2 Financeiro, Fundos, Estornos e Missões (Decisões E1–E6)
* **Imutabilidade de Lançamentos (`E4`):** Proibido `UPDATE` ou `DELETE` em `lancamentos_financeiros`. Toda correção cria um novo lançamento com `tipo = 'ESTORNO'` e `lancamento_estornado_id` apontando para o registro original, exigindo justificativa e registrando autor/timestamp.
* **Fechamento Mensal (`MesFechadoPolicy` + `E3`):** Uma vez fechada a competência (`YYYY-MM`) na tabela `fechamentos_mensais`, nenhum lançamento (`ENTRADA`, `SAIDA` ou `ESTORNO`) pode ser gravado naquela competência. Erros descobertos após o fechamento são estornados na competência aberta seguinte, referenciando o lançamento original.
* **Fundos Designados (`E2`):** Tabela `fundos` pré-populada com `GERAL`, `MISSOES` e `CONSTRUCAO`. Lançamentos vinculam-se a um `fundo_id`.
* **Cálculo do Repasse Missionário (`E1`):**
  * Os compromissos missionários são valores fixos mensais cadastrados por missionário/projeto (`compromissos_missionarios`, ex.: R$ 1.800,00 + R$ 1.200,00 = R$ 3.000,00).
  * A receita dedicada vem dos lançamentos no fundo `MISSOES` (ofertas missionárias dos membros, separadas do dízimo).
  * No fechamento mensal, o `CalculoMissoesService` apura:
    * `total_compromissos_centavos` = soma dos repasses fixos ativos.
    * `total_arrecadado_missoes_centavos` = soma das entradas líquidas no fundo `MISSOES` na competência.
    * `complemento_caixa_geral_centavos` = `max(0, total_compromissos_centavos - total_arrecadado_missoes_centavos)` (se faltar, o caixa geral cobre a diferença).
    * `saldo_fundo_missoes_centavos` = `max(0, total_arrecadado_missoes_centavos - total_compromissos_centavos)` (se sobrar, permanece acumulado no fundo `MISSOES` para os meses seguintes).
* **Integração EBD ↔ Financeiro (`E5`):** Ao registrar a oferta de uma classe na chamada da EBD, o sistema cria automaticamente um registro em `ofertas_ebd_pendentes` (`status = 'PENDENTE'`). A Tesouraria visualiza a pendência e, ao confirmar o recebimento físico do envelope, o Use Case `ConfirmarOfertaEbdUseCase` efetiva o lançamento no fundo `GERAL` e marca como `'CONFIRMADA'`, evitando dupla contagem.

### 6.3 Escalas de Culto e Importação de Legado (Decisões C6, C7)
* **Bloqueio de Conflito de Escala (`ConflitoEscalaPolicy`):** Impede escalar o mesmo `membro_id` em duas funções/ministérios diferentes no mesmo `culto_id` (data + horário sobrepostos).
* **Importação de Legado (`C6`, `C7`):**
  * O parse de `.csv` ou `.xlsx` roda 100% no navegador em um **Web Worker** dedicado (carregado sob demanda apenas na tela de importação), validando o formato e gerando um relatório prévio de linhas válidas vs. rejeitadas antes do envio.
  * O frontend envia lotes de até 50 registros (`POST /api/importacao/lote`) com `import_id` (UUID v7). O backend revalida todas as regras de domínio, deduplica por `cpf` (quando informado) e executa cada lote de forma **atômica (tudo-ou-nada)** e idempotente.

---

## 7. Arquitetura do Backend em Rust (`backend-rust/`)

### 7.1 Separação de Crates (Decisão B6 — Cobertura Unitária 100% Nativa)
Para garantir que `cargo test` e `cargo llvm-cov --fail-under-lines 100` rodem nativamente em `x86_64` / `aarch64` sem depender do runtime `wasm32` do Cloudflare Workers:

```text
backend-rust/
├── Cargo.toml                  # Workspace virtual (members: ["crates/core", "crates/worker"])
├── wrangler.toml               # Config Cloudflare Workers + Static Assets + Cron Trigger
├── migrations/
│   ├── 0001_schema_inicial_strict.sql
│   └── 0002_indices_e_seed_inicial.sql
├── crates/
│   ├── core/                   # 100% Rust puro (zero dependência de worker-rs). Cobertura 100% obrigatória.
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── domain/
│   │       │   ├── shared/     # AuditInfo, RequestContext, AppError (códigos i18n), ValueObjects (Cpf, Email, MoneyCentavos, UuidV7)
│   │       │   ├── rbac/       # Perfil, Acao, Escopo, PermissaoPolicy
│   │       │   ├── membros/    # Membro, TermoConsentimento, MembroRepository (trait)
│   │       │   ├── ebd/        # ClasseEbd, ChamadaEbd, PresencaAluno, OfertaEbdPendente, EbdRepository (trait)
│   │       │   ├── celulas/    # Celula, ReuniaoCelula, CelulaRepository (trait)
│   │       │   ├── escalas/    # Culto, EscalaItem, ConflitoEscalaPolicy, EscalaRepository (trait)
│   │       │   └── financeiro/ # Fundo, LancamentoFinanceiro, FechamentoMensal, CompromissoMissionario, CalculoMissoesService, MesFechadoPolicy, FinanceiroRepository (trait)
│   │       ├── application/
│   │       │   ├── ports/      # DbPort (batch/pipeline), FileStoragePort, IdempotencyPort, TelemetryLogger, ClockPort
│   │       │   ├── auth/       # ObterSessaoAtualUseCase, CriarConviteUseCase, AceitarConviteUseCase, LogoutUseCase
│   │       │   ├── membros/    # CadastrarMembroUseCase, AtualizarMembroUseCase, PesquisarMembrosUseCase, AnonimizarMembroUseCase, ExportarLgpdMembroUseCase
│   │       │   ├── ebd/        # RegistrarChamadaUseCase, PesquisarChamadasUseCase
│   │       │   ├── celulas/    # RegistrarReuniaoCelulaUseCase, PesquisarCelulasUseCase
│   │       │   ├── escalas/    # CriarEscalaUseCase, SubstituirEscaladoUseCase, PesquisarEscalasUseCase
│   │       │   ├── financeiro/ # CriarLancamentoUseCase, EstornarLancamentoUseCase, GerarUrlUploadComprovanteUseCase, ConfirmarOfertaEbdUseCase, FecharMesUseCase
│   │       │   └── importacao/ # ImportarLoteLegadoUseCase
│   │       └── presentation/   # DTOs mínimos por perfil, Mappers manuais From/TryFrom, Router agnóstico de runtime
│   └── worker/                 # Adaptador fino wasm32-unknown-unknown (worker-rs) + testes de integração contra sqld
│       └── src/
│           ├── lib.rs          # #[event(fetch)] + #[event(scheduled)] + Composition Root (DI)
│           ├── turso_http.rs   # Implementação de DbPort via fetch (protocolo Hrana batch/pipeline)
│           ├── storage/        # R2PresignedAdapter (prod) + LocalDiskStorageAdapter (dev/docker)
│           ├── middlewares/    # DevAuthGuard (feature dev-auth), SessionAuthGuard, PayloadGuard (64KB), IdempotencyGuard, SecurityHeaders (CSP)
│           └── telemetry.rs    # WorkersLogsLogger (JSON sem PII)
```

---

## 8. Modelagem Estrita de Banco de Dados (Turso / libSQL)

Todas as tabelas usam `STRICT` e `CHECK(length(...))` explícito.

### 8.1 Migration `0001_schema_inicial_strict.sql`

```sql
CREATE TABLE _schema_migrations (
    version TEXT PRIMARY KEY CHECK (length(version) <= 64),
    applied_at TEXT NOT NULL CHECK (length(applied_at) <= 32)
) STRICT;

CREATE TABLE idempotency_keys (
    idempotency_key TEXT PRIMARY KEY CHECK (length(idempotency_key) = 36),
    user_id TEXT NOT NULL CHECK (length(user_id) = 36),
    request_hash TEXT NOT NULL CHECK (length(request_hash) = 64),
    status_code INT NOT NULL CHECK (status_code BETWEEN 100 AND 599),
    response_body TEXT NOT NULL CHECK (length(response_body) <= 65536),
    expires_at TEXT NOT NULL CHECK (length(expires_at) <= 32)
) STRICT;

CREATE TABLE membros (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    nome_completo TEXT NOT NULL CHECK (length(nome_completo) BETWEEN 3 AND 120),
    nome_exibicao TEXT NOT NULL CHECK (length(nome_exibicao) BETWEEN 2 AND 60),
    cpf TEXT CHECK (cpf IS NULL OR length(cpf) = 11),
    telefone TEXT CHECK (telefone IS NULL OR length(telefone) <= 20),
    email TEXT CHECK (email IS NULL OR length(email) <= 120),
    auth0_sub TEXT CHECK (auth0_sub IS NULL OR length(auth0_sub) <= 128),
    perfil TEXT NOT NULL CHECK (perfil IN ('Admin', 'Secretaria', 'Tesouraria', 'ProfessorEBD', 'LiderCelula', 'LiderMinisterio', 'Membro')),
    data_batismo TEXT CHECK (data_batismo IS NULL OR length(data_batismo) = 10),
    ativo INT NOT NULL DEFAULT 1 CHECK (ativo IN (0, 1)),
    consentimento_lgpd_versao TEXT NOT NULL CHECK (length(consentimento_lgpd_versao) <= 16),
    consentimento_lgpd_em TEXT NOT NULL CHECK (length(consentimento_lgpd_em) <= 32),
    retencao_ate TEXT CHECK (retencao_ate IS NULL OR length(retencao_ate) <= 32),
    anonimizado_em TEXT CHECK (anonimizado_em IS NULL OR length(anonimizado_em) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE convites_acesso (
    token_hash TEXT PRIMARY KEY CHECK (length(token_hash) = 64),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    email_destino TEXT NOT NULL CHECK (length(email_destino) <= 120),
    expires_at TEXT NOT NULL CHECK (length(expires_at) <= 32),
    usado_em TEXT CHECK (usado_em IS NULL OR length(usado_em) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE sessoes (
    id TEXT PRIMARY KEY CHECK (length(id) = 64),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    user_id TEXT NOT NULL REFERENCES membros(id),
    indexeddb_key_b64 TEXT NOT NULL CHECK (length(indexeddb_key_b64) BETWEEN 32 AND 64),
    device_expires_at TEXT NOT NULL CHECK (length(device_expires_at) <= 32),
    expires_at TEXT NOT NULL CHECK (length(expires_at) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE auditoria_acesso_dados (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    actor_user_id TEXT NOT NULL REFERENCES membros(id),
    target_membro_id TEXT NOT NULL REFERENCES membros(id),
    campos_acessados TEXT NOT NULL CHECK (length(campos_acessados) <= 120),
    trace_id TEXT NOT NULL CHECK (length(trace_id) <= 64),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

-- Módulo EBD
CREATE TABLE ebd_classes (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    nome TEXT NOT NULL CHECK (length(nome) BETWEEN 2 AND 80),
    faixa_etaria TEXT CHECK (faixa_etaria IS NULL OR length(faixa_etaria) <= 40),
    professor_id TEXT NOT NULL REFERENCES membros(id),
    ativa INT NOT NULL DEFAULT 1 CHECK (ativa IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE ebd_matriculas (
    classe_id TEXT NOT NULL REFERENCES ebd_classes(id),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    PRIMARY KEY (classe_id, membro_id)
) STRICT;

CREATE TABLE ebd_chamadas (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    classe_id TEXT NOT NULL REFERENCES ebd_classes(id),
    data_aula TEXT NOT NULL CHECK (length(data_aula) = 10), -- YYYY-MM-DD (America/Sao_Paulo)
    visitantes_qtd INT NOT NULL DEFAULT 0 CHECK (visitantes_qtd >= 0),
    biblias_qtd INT NOT NULL DEFAULT 0 CHECK (biblias_qtd >= 0),
    revistas_qtd INT NOT NULL DEFAULT 0 CHECK (revistas_qtd >= 0),
    oferta_centavos INT NOT NULL DEFAULT 0 CHECK (oferta_centavos >= 0),
    registrado_por TEXT NOT NULL REFERENCES membros(id),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32),
    UNIQUE (classe_id, data_aula)
) STRICT;

CREATE TABLE ebd_presencas (
    chamada_id TEXT NOT NULL REFERENCES ebd_chamadas(id),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    presente INT NOT NULL CHECK (presente IN (0, 1)),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32),
    PRIMARY KEY (chamada_id, membro_id)
) STRICT;

-- Módulo Células
CREATE TABLE celulas (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    nome TEXT NOT NULL CHECK (length(nome) BETWEEN 2 AND 80),
    lider_id TEXT NOT NULL REFERENCES membros(id),
    anfitriao_nome TEXT NOT NULL CHECK (length(anfitriao_nome) BETWEEN 2 AND 100),
    dia_semana INT NOT NULL CHECK (dia_semana BETWEEN 0 AND 6),
    horario TEXT NOT NULL CHECK (length(horario) = 5), -- HH:MM
    ativa INT NOT NULL DEFAULT 1 CHECK (ativa IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32)
) STRICT;

CREATE TABLE celula_reunioes (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    celula_id TEXT NOT NULL REFERENCES celulas(id),
    data_reuniao TEXT NOT NULL CHECK (length(data_reuniao) = 10),
    presentes_qtd INT NOT NULL CHECK (presentes_qtd >= 0),
    visitantes_qtd INT NOT NULL DEFAULT 0 CHECK (visitantes_qtd >= 0),
    oferta_centavos INT NOT NULL DEFAULT 0 CHECK (oferta_centavos >= 0),
    pedidos_oracao TEXT CHECK (pedidos_oracao IS NULL OR length(pedidos_oracao) <= 1000),
    registrado_por TEXT NOT NULL REFERENCES membros(id),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    UNIQUE (celula_id, data_reuniao)
) STRICT;

-- Módulo Escalas de Culto
CREATE TABLE cultos (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    titulo TEXT NOT NULL CHECK (length(titulo) BETWEEN 3 AND 80),
    data_culto TEXT NOT NULL CHECK (length(data_culto) = 10),
    horario_inicio TEXT NOT NULL CHECK (length(horario_inicio) = 5),
    horario_fim TEXT NOT NULL CHECK (length(horario_fim) = 5),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE escalas_itens (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    culto_id TEXT NOT NULL REFERENCES cultos(id),
    ministerio TEXT NOT NULL CHECK (length(ministerio) BETWEEN 2 AND 50),
    funcao TEXT NOT NULL CHECK (length(funcao) BETWEEN 2 AND 50),
    membro_id TEXT NOT NULL REFERENCES membros(id),
    confirmado INT NOT NULL DEFAULT 0 CHECK (confirmado IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
    updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32),
    UNIQUE (culto_id, membro_id)
) STRICT;

-- Módulo Financeiro & Missões
CREATE TABLE fundos (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    codigo TEXT NOT NULL CHECK (length(codigo) BETWEEN 2 AND 30),
    nome TEXT NOT NULL CHECK (length(nome) BETWEEN 2 AND 80),
    compoe_base_missoes INT NOT NULL DEFAULT 0 CHECK (compoe_base_missoes IN (0, 1)),
    ativo INT NOT NULL DEFAULT 1 CHECK (ativo IN (0, 1)),
    UNIQUE (church_id, codigo)
) STRICT;

CREATE TABLE compromissos_missionarios (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    missionario_nome TEXT NOT NULL CHECK (length(missionario_nome) BETWEEN 3 AND 100),
    campo_missionario TEXT NOT NULL CHECK (length(campo_missionario) BETWEEN 2 AND 100),
    valor_mensal_centavos INT NOT NULL CHECK (valor_mensal_centavos > 0),
    ativo INT NOT NULL DEFAULT 1 CHECK (ativo IN (0, 1)),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE fechamentos_mensais (
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    competencia TEXT NOT NULL CHECK (length(competencia) = 7), -- YYYY-MM
    total_entradas_centavos INT NOT NULL,
    total_saidas_centavos INT NOT NULL,
    repasse_missoes_total_centavos INT NOT NULL,
    complemento_caixa_missoes_centavos INT NOT NULL,
    fechado_por TEXT NOT NULL REFERENCES membros(id),
    fechado_em TEXT NOT NULL CHECK (length(fechado_em) <= 32),
    PRIMARY KEY (church_id, competencia)
) STRICT;

CREATE TABLE lancamentos_financeiros (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    fundo_id TEXT NOT NULL REFERENCES fundos(id),
    competencia TEXT NOT NULL CHECK (length(competencia) = 7),
    tipo TEXT NOT NULL CHECK (tipo IN ('ENTRADA', 'SAIDA', 'ESTORNO')),
    categoria TEXT NOT NULL CHECK (length(categoria) BETWEEN 2 AND 60),
    valor_centavos INT NOT NULL CHECK (valor_centavos > 0),
    descricao TEXT NOT NULL CHECK (length(descricao) BETWEEN 3 AND 250),
    membro_id TEXT REFERENCES membros(id),
    lancamento_estornado_id TEXT REFERENCES lancamentos_financeiros(id),
    comprovante_key TEXT CHECK (comprovante_key IS NULL OR length(comprovante_key) <= 255),
    comprovante_sha256 TEXT CHECK (comprovante_sha256 IS NULL OR length(comprovante_sha256) = 64),
    criado_por TEXT NOT NULL REFERENCES membros(id),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;

CREATE TABLE ofertas_ebd_pendentes (
    id TEXT PRIMARY KEY CHECK (length(id) = 36),
    church_id TEXT NOT NULL CHECK (length(church_id) = 36),
    chamada_id TEXT NOT NULL UNIQUE REFERENCES ebd_chamadas(id),
    valor_centavos INT NOT NULL CHECK (valor_centavos > 0),
    status TEXT NOT NULL CHECK (status IN ('PENDENTE', 'CONFIRMADA')),
    lancamento_id TEXT REFERENCES lancamentos_financeiros(id),
    confirmado_por TEXT REFERENCES membros(id),
    confirmado_em TEXT CHECK (confirmado_em IS NULL OR length(confirmado_em) <= 32),
    created_at TEXT NOT NULL CHECK (length(created_at) <= 32)
) STRICT;
```

### 8.2 Migration `0002_indices_e_seed_inicial.sql`
* Índices compostos iniciando por `church_id` para todas as buscas frequentes (`membros(church_id, ativo, nome_exibicao)`, `lancamentos_financeiros(church_id, competencia, fundo_id)`, `escalas_itens(church_id, culto_id)`, `ebd_chamadas(church_id, classe_id, data_aula)`).
* Seed inicial da igreja padrão (`DEFAULT_CHURCH_ID = '01930000-0000-7000-8000-000000000001'`), dos três fundos (`GERAL`, `MISSOES`, `CONSTRUCAO`) e de um usuário `Admin` inicial (`01930000-0000-7000-8000-000000000002`) para o modo `dev-auth`.

---

## 9. Arquitetura do Frontend em Vue.js 3 (`frontend-vue/`)

* **MVVM + Clean Architecture + Atomic Design:**
  * `views/*.page.vue`: Apenas marcação semântica/WCAG e bindings reativos (`v-model`, `@submit.prevent`). Zero regras de negócio ou `fetch`.
  * `viewmodels/*.viewmodel.ts`: Composables tipados gerenciando estado, validação prévia, chamadas aos Use Cases e anúncios via `useAnnouncer()`.
  * `infrastructure/offline/`:
    * `indexeddb_cipher.ts`: Cifra os dados locais da EBD e Escalas com AES-GCM-256 usando a chave fornecida pelo backend em `/api/auth/me` (mantida como `CryptoKey` não-exportável em memória; se o usuário der F5 offline, exibe tela clara solicitando reconexão para desbloquear a sessão local — Decisão `G6`).
    * `outbox_queue.ts`: Fila persistente para chamadas EBD offline com `Idempotency-Key` (UUID v7) gerada antes da gravação na fila (`G2`), sincronizada automaticamente no evento `window.online`.
  * `infrastructure/workers/importacao.worker.ts`: Web Worker carregado sob demanda (`import()`) que faz o parse de `.csv` e `.xlsx` no navegador do cliente sem travar a UI nem consumir CPU do Worker Cloudflare (`C6`).

---

## 10. Ambiente Local Docker & Execução Automatizada de Testes

Para que o agente de código suba a stack completa localmente e valide todos os quality gates antes de encerrar:

### 10.1 Estrutura `docker-compose.yml` na Raiz do Projeto

```yaml
services:
  sqld:
    image: ghcr.io/tursodatabase/libsql-server:latest
    ports:
      - "8080:8080"
    environment:
      - SQLD_NODE=primary
    volumes:
      - sqld_data:/var/lib/sqld
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/health"]
      interval: 3s
      timeout: 3s
      retries: 10

  app:
    build:
      context: .
      dockerfile: Dockerfile.dev
    ports:
      - "8787:8787"
    depends_on:
      sqld:
        condition: service_healthy
    environment:
      - APP_ENV=dev
      - TURSO_URL=http://sqld:8080
      - TURSO_AUTH_TOKEN=local-dev-token
      - DEV_AUTH_PROFILE=Admin
      - DEV_AUTH_USER_ID=01930000-0000-7000-8000-000000000002
      - LOCAL_STORAGE_DIR=/data/storage
    volumes:
      - local_storage:/data/storage

volumes:
  sqld_data:
  local_storage:
```

### 10.2 Sequência de Execução e Quality Gates (Obrigatórios para Conclusão)

O agente de desenvolvimento deve executar as Fases 1 a 6 em ordem e **só considerar a tarefa concluída** após todos os comandos abaixo passarem com saída `0`:

1. **Fase 1 (Fundação & Docker):** Criar workspace Rust (`core` + `worker`), migrations `0001`/`0002`, client HTTP Hrana para `sqld`, `LocalDiskStorageAdapter`, `dev-auth`, frontend Vue 3 + Tailwind + `vue-i18n` + componentes acessíveis base, `Dockerfile.dev` e `docker-compose.yml`.
2. **Fase 2 (Membros & LGPD):** CRUD completo, máscara por RBAC, log de leitura de CPF/telefone, anonimização e exportação LGPD.
3. **Fase 3 (EBD Online + Offline):** Classes, matrículas, chamada dominical, folha A4 imprimível, IndexedDB cifrado e Outbox idempotente.
4. **Fase 4 (Escalas & Células):** Cultos, escalas com bloqueio de conflito, PDF/impressão e reuniões de células.
5. **Fase 5 (Financeiro, Missões & Anexos):** Lançamentos imutáveis, estornos, fundos, cálculo de repasse missionário, confirmação de oferta EBD, upload/download via URLs assinadas no mock local e balancete PDF.
6. **Fase 6 (Importação de Legado):** Web Worker CSV/XLSX, preview de erros e envio em lotes idempotentes.
7. **Validação Final Automatizada (Quality Gates):**
   * `cargo clippy --workspace --all-targets -- -D warnings`
   * `cargo llvm-cov -p core --fail-under-lines 100` (100% de cobertura unitária no núcleo de domínio e aplicação)
   * `cargo test -p worker --test '*'` (testes de integração contra `sqld` validando `STRICT`, `CHECK`, transações batch, idempotência e isolamento RBAC)
   * `npm --prefix frontend-vue run type-check`
   * `npm --prefix frontend-vue run test:unit -- --coverage` (100% nos ViewModels, Use Cases e Helpers)
   * `docker compose up -d --build` (deixando a aplicação rodando e saudável em `http://localhost:8787`)
   * `npx playwright test` (testes E2E ponta a ponta cobrindo todos os módulos, troca de perfis RBAC, fluxo offline da EBD e auditoria automatizada `axe-core` WCAG 2.2 AA com zero violações).
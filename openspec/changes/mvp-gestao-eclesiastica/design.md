# Design: mvp-gestao-eclesiastica

## Context & Constraints
- **Referências:** `AGENTS.md`, `docs/11.0.0/prd/genova-church.md` (prevalece), `docs/11.0.0/design/mockup-telas.webp`. O grafo atual contém somente docs; `memorygraph` não tem decisões deste projeto.
- **Restrições:** `core` sem `worker-rs`; zero PII em logs; autorização no backend; `church_id` em toda query; Rust e Node somente em containers; repositório público; limites Cloudflare Free (10 ms CPU, 50 subrequests).
- Os contratos deste documento são compartilhados. As Fases 2 a 6 os reutilizam e não os alteram sem registrar o motivo aqui.

## Referência visual

### Layout e navegação (mockup)
- **Shell:** topbar `brand` com logo (livro e cruz em gold, "Genova" branco, "Church" gold) e avatar de iniciais. Sidebar vertical `green` com ícone + rótulo. O item ativo tem fundo mais claro e barra lateral gold.
- **Conteúdo:** fundo `cream`, cards `surface` com borda `line`, raio 8–12 px, `<h1>` à esquerda e ação primária (`+ Novo ...`) à direita.
- **Componentes:** tabela com busca, filtro e paginação; ficha com avatar, nome, botão "Editar" e abas; cards de classe EBD (ícone, nome, faixa etária, professor, total de alunos); chamada como lista com iniciais e toggle presente/ausente com total no rodapé; importação em stepper "1 Arquivo, 2 Conferência, 3 Concluir" com área de drop; financeiro com cards Entradas (verde) e Saídas (laranja); células em lista com dia, horário, anfitrião e total.
- **Acesso:** painel dividido (marca em `green` à esquerda, formulário à direita).
- **Menu:** Início, Membros, EBD, Escalas, Células, Financeiro, Importação, Sair. Itens filtrados pelas permissões de `/api/auth/me`.
- **Mobile (< 768 px):** sidebar vira drawer acionado por botão, com focus trap e `Esc`; tabelas rolam em contêiner focável; cards em coluna única.

### Tokens (Tailwind `theme.colors`, também como CSS variables)
| Token | Hex | Uso |
| --- | --- | --- |
| brand | `#0D4B3B` | topbar, botão primário (texto branco) |
| green | `#103F35` | sidebar |
| accent | `#247A67` | links e ícones sobre `surface`/`cream` |
| accent-strong | `#1F6B5A` | texto sobre `accent-soft` (accent puro fica abaixo de 4.5:1) |
| accent-soft | `#E7F2EB` | fundo de destaque e badge de sucesso |
| gold | `#C99524` | decorativo, ícones, barra ativa; nunca texto pequeno |
| gold-on-dark | `#E0B04A` | texto gold sobre `brand`/`green` |
| gold-ink | `#7A5A0F` | texto gold sobre `surface`/`gold-soft` |
| gold-soft | `#FFF4D8` | badge de pendência e avisos |
| cream / surface | `#F5F5EF` / `#FFFFFF` | página / cards |
| ink / muted | `#17352D` / `#52645B` | texto / texto secundário |
| line | `#DAE3DA` | divisórias decorativas |
| line-strong | `#6E8378` | borda de input (3:1 não textual) |
| danger | `#A32D22` | erro e saídas financeiras em texto |

Tema Alto Contraste: classe `.hc` no `<html>` com preto, branco e amarelo; preferência em `localStorage`. Status nunca depende só de cor (ícone + texto).

## Contracts & Data Model

### Estrutura de pastas
```text
/
├── docker-compose.yml  Dockerfile.dev  Dockerfile.tools  .gitattributes (*.sh eol=lf)
├── scripts/            app-entrypoint.sh, seed-demo.mjs, quality-gates.sh
├── backend-rust/
│   ├── Cargo.toml  wrangler.toml
│   ├── migrations/     0001_..., 0002_..., 0003_vinculos_e_invariantes.sql
│   ├── scripts/migrate.mjs
│   ├── crates/core/src/
│   │   ├── domain/{shared,rbac,membros,ebd,celulas,escalas,financeiro,importacao}/
│   │   ├── application/{ports,auth,membros,ebd,celulas,escalas,financeiro,importacao,rotina}/
│   │   ├── infrastructure/{hrana,sql/<modulo>}/   # codec Hrana e repositórios SQL sobre DbPort
│   │   ├── presentation/{http,router,<modulo>/{routes,dto}}/
│   │   └── testing/    # fakes: FakeDb, FixedClock, SeqIds, FakeStorage
│   └── crates/worker/{src/{lib,transport,storage,telemetry}.rs, tests/<modulo>_it.rs}
├── frontend-vue/src/
│   ├── app/            router, module-registry, AppShell
│   ├── shared/         components/{atoms,molecules,organisms}, composables, helpers, http
│   ├── modules/<modulo>/{index.ts,views,viewmodels,use-cases,repository,components,i18n/pt-BR.json}
│   └── infrastructure/{offline,workers}
└── e2e/                specs/<modulo>.spec.ts, fixtures, playwright.config.ts
```
Módulos: `membros`, `ebd`, `escalas`, `celulas`, `financeiro`, `importacao`. A Fase 1 cria todas as pastas backend com `register()` vazio e a matriz RBAC completa. As fases seguintes editam somente o próprio módulo.

### DbPort
```rust
pub enum DbValue { Null, Integer(i64), Text(String) }
pub struct Stmt { pub sql: String, pub args: Vec<DbValue> }
pub struct QueryResult { pub rows: Vec<Row>, pub rows_affected: u64 } // Row::text/int/opt_text por nome de coluna

#[async_trait(?Send)]
pub trait DbPort {
    async fn query(&self, stmt: Stmt) -> Result<QueryResult, DbError>;
    async fn batch(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError>;       // 1 round trip, sem atomicidade
    async fn transaction(&self, stmts: Vec<Stmt>) -> Result<Vec<QueryResult>, DbError>; // atômico
}
pub enum DbError { Unique(String), Check(String), ForeignKey, Trigger(String), Unavailable, Protocol(String) }
```
- `HranaDb<T: HttpTransport>` (em `core`) implementa `DbPort` sobre `POST /v2/pipeline`. `transaction` usa `batch` Hrana com `BEGIN`, passos condicionados ao anterior, `COMMIT` e `ROLLBACK` condicional. Inteiros Hrana trafegam como string.
- `HttpTransport` tem duas implementações: `fetch` no `worker` e cliente nativo nos testes de integração.
- SQL sempre parametrizado. Nenhuma concatenação de entrada do usuário.

### Outros ports
`ClockPort::now_utc()`, `IdPort::uuid_v7()`, `RandomPort::bytes(n)`, `TelemetryLogger::log(LogEvent { level, trace_id, user_id, code, route_pattern, status, duration_ms })`, `IdempotencyPort`, `FileStoragePort { presign_put(key, content_type, max_bytes, ttl), presign_get(key, ttl), head(key), list(prefix), delete(key) }`, `IdentityProviderPort` e `MailerPort` (Fase 7: somente fakes). `LogEvent` não aceita texto livre.

### RequestContext
```rust
pub struct RequestContext { pub church_id: Uuid, pub user_id: Uuid, pub perfil: Perfil, pub trace_id: String }
```
Criado somente pelos guards. `church_id` nunca vem do cliente.

### Router e registro de rotas
```rust
pub fn register(r: &mut Router) {                       // presentation/<modulo>/routes.rs
    r.get("/api/membros", Acao::MembroListar, listar);
    r.post("/api/membros", Acao::MembroEditar, criar).idempotency(Idem::Optional);
}
pub type Handler = for<'a> fn(HandlerInput<'a>) -> LocalBoxFuture<'a, Result<HttpResponse, AppError>>;
pub struct HandlerInput<'a> { pub state: &'a AppState, pub ctx: &'a RequestContext, pub escopo: Escopo, pub req: &'a HttpRequest }
```
- `HttpRequest { method, path, params, query, headers, body }` e `HttpResponse { status, headers, body }` são tipos do `core`; o `worker` apenas converte.
- Pipeline: trava `dev-auth`/`APP_ENV` -> `trace_id` -> match -> auth guard -> checagem de `Origin` e `Content-Type` em mutações -> `PayloadGuard` (64 KB) -> RBAC (`Negado` = 403) -> idempotência -> handler -> `SecurityHeaders` -> log.
- `AppState` guarda os ports em `Rc<dyn ...>`. Handlers instanciam repositórios e use cases a partir deles.
- O handler aplica o filtro de `escopo` na query. Registro fora do escopo responde 404.

### Formato HTTP
- Erro: `{ "code": "ERR_...", "params": {}, "fields": [{ "field": "cpf", "code": "ERR_CPF_INVALIDO", "params": {} }], "trace_id": "..." }`. `fields` é opcional. Nunca há texto humano.
- Status: 400 `ERR_JSON_INVALIDO`; 401 `ERR_NAO_AUTENTICADO`; 403 `ERR_ACESSO_NEGADO`; 404 `ERR_NAO_ENCONTRADO`; 409 conflitos; 413 `ERR_PAYLOAD_GRANDE`; 422 validação e regra de negócio; 500 `ERR_INTERNO`; 501 `ERR_FUNCIONALIDADE_DESABILITADA`; 503 `ERR_BANCO_INDISPONIVEL`.
- Listas: `?page=1&page_size=20` (máx. 100) -> `{ "items": [], "page": 1, "page_size": 20, "total": 0 }`.
- JSON em `snake_case`; dinheiro em `*_centavos`; instantes UTC ISO-8601 com `Z`; datas `YYYY-MM-DD`; competência `YYYY-MM`.
- Criação responde `201 { "id": "..." }`. Respostas de mutação nunca contêm CPF, telefone ou e-mail, porque `idempotency_keys.response_body` as persiste.

### Frontend: registro de módulo, menu e i18n
```ts
// modules/<modulo>/index.ts
export default {
  id: 'membros',
  routes: [{ path: '/membros', component: () => import('./views/MembrosList.page.vue'),
             meta: { titleKey: 'membros.title', acao: 'MembroListar' } }],
  menu: [{ to: '/membros', labelKey: 'membros.menu', icon: 'users', order: 20, acao: 'MembroListar' }],
} satisfies AppModule
```
- `app/module-registry.ts` usa `import.meta.glob('../modules/*/index.ts', { eager: true })` e o mesmo para `modules/*/i18n/pt-BR.json`. Um módulo novo não edita arquivo central. Chaves i18n usam o id do módulo como raiz.
- Ordem do menu: Membros 20, EBD 30, Escalas 40, Células 50, Financeiro 60, Importação 70.
- `shared/http/apiClient.ts`: base `/api`, headers dev, `Idempotency-Key`, conversão em `ApiError { code, params, fields, traceId, status }`, detecção de offline.
- MVVM: `.page.vue` só marcação; viewmodel usa use cases; use cases usam a interface do repository. Componentes base: `FormField`, `AppButton`, `DataTable`, `Modal`, `Drawer`, `Tabs`, `Pagination`, `SkipLink`, `LiveAnnouncer`; composables `useAnnouncer`, `useFocusTrap`, `useRouteFocus`.
- Cobertura 100% (Vitest): `**/viewmodels/**`, `**/use-cases/**`, `shared/helpers/**`.

### Migration 0003 (aditiva; `0001` é a cópia literal do PRD §8.1; `0002` segue §8.2)
```sql
ALTER TABLE membros ADD COLUMN vinculo TEXT NOT NULL DEFAULT 'MEMBRO' CHECK (vinculo IN ('MEMBRO','CONGREGADO','VISITANTE'));
CREATE UNIQUE INDEX ux_membros_church_cpf ON membros(church_id, cpf) WHERE cpf IS NOT NULL;

CREATE TABLE celula_membros (
  celula_id TEXT NOT NULL REFERENCES celulas(id), membro_id TEXT NOT NULL REFERENCES membros(id),
  church_id TEXT NOT NULL CHECK (length(church_id) = 36), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (celula_id, membro_id)) STRICT;
CREATE TABLE ministerio_lideres (
  church_id TEXT NOT NULL CHECK (length(church_id) = 36),
  ministerio TEXT NOT NULL COLLATE NOCASE CHECK (length(ministerio) BETWEEN 2 AND 50),
  membro_id TEXT NOT NULL REFERENCES membros(id), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (church_id, ministerio, membro_id)) STRICT;
CREATE TABLE ministerio_membros (
  church_id TEXT NOT NULL CHECK (length(church_id) = 36),
  ministerio TEXT NOT NULL COLLATE NOCASE CHECK (length(ministerio) BETWEEN 2 AND 50),
  membro_id TEXT NOT NULL REFERENCES membros(id), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (church_id, ministerio, membro_id)) STRICT;
CREATE TABLE ebd_chamada_campos (
  chamada_id TEXT NOT NULL REFERENCES ebd_chamadas(id),
  campo TEXT NOT NULL CHECK (campo IN ('visitantes_qtd','biblias_qtd','revistas_qtd','oferta_centavos')),
  updated_at TEXT NOT NULL CHECK (length(updated_at) <= 32), PRIMARY KEY (chamada_id, campo)) STRICT;
CREATE TABLE importacao_lotes (
  import_id TEXT NOT NULL CHECK (length(import_id) = 36), lote_seq INT NOT NULL CHECK (lote_seq >= 1),
  church_id TEXT NOT NULL CHECK (length(church_id) = 36), tipo TEXT NOT NULL CHECK (tipo IN ('MEMBROS','SALDOS')),
  request_hash TEXT NOT NULL CHECK (length(request_hash) = 64),
  inseridos INT NOT NULL CHECK (inseridos >= 0), ignorados INT NOT NULL CHECK (ignorados >= 0),
  criado_por TEXT NOT NULL REFERENCES membros(id), created_at TEXT NOT NULL CHECK (length(created_at) <= 32),
  PRIMARY KEY (church_id, import_id, lote_seq)) STRICT;

CREATE INDEX ix_celula_membros ON celula_membros(church_id, membro_id);
CREATE INDEX ix_ministerio_membros ON ministerio_membros(church_id, membro_id);
CREATE UNIQUE INDEX ux_lancamento_estorno ON lancamentos_financeiros(lancamento_estornado_id) WHERE lancamento_estornado_id IS NOT NULL;

CREATE TRIGGER trg_lancamento_sem_update BEFORE UPDATE ON lancamentos_financeiros
BEGIN SELECT RAISE(ABORT, 'ERR_LANCAMENTO_IMUTAVEL'); END;
CREATE TRIGGER trg_lancamento_sem_delete BEFORE DELETE ON lancamentos_financeiros
BEGIN SELECT RAISE(ABORT, 'ERR_LANCAMENTO_IMUTAVEL'); END;
CREATE TRIGGER trg_lancamento_mes_fechado BEFORE INSERT ON lancamentos_financeiros
WHEN EXISTS (SELECT 1 FROM fechamentos_mensais f WHERE f.church_id = NEW.church_id AND f.competencia = NEW.competencia)
BEGIN SELECT RAISE(ABORT, 'ERR_COMPETENCIA_FECHADA'); END;
```

### Runner de migrations
`backend-rust/scripts/migrate.mjs` (Node, zero dependências):
1. Aguarda `GET {TURSO_URL}/health` (até 60 s).
2. Consulta `sqlite_master`; se `_schema_migrations` não existe, nada foi aplicado.
3. Para cada `migrations/NNNN_*.sql` pendente, em ordem, envia um request Hrana `sequence` com `BEGIN; <arquivo>; INSERT INTO _schema_migrations ...; COMMIT;`. O `sequence` evita separar statements (triggers têm `;`).
4. Erro: o stream fecha sem commit (rollback) e o script sai com código 1.

A `0001` cria `_schema_migrations` na mesma transação que registra a própria versão. O `app-entrypoint.sh` roda o runner antes do `wrangler dev`.

### Ambiente Docker
- `sqld`: `"${SQLD_BIND:-127.0.0.1}:${SQLD_HOST_PORT:-8080}:8080"`. A porta 8080 está ocupada nesta máquina: usar `SQLD_HOST_PORT=18080`.
- `app`: `"${APP_BIND:-127.0.0.1}:${APP_HOST_PORT:-8787}:8787"`; `TURSO_URL=http://sqld:8080`. Bind em loopback porque `dev-auth` concede Admin sem senha.
- Healthcheck do `sqld`: verificar primeiro o que a imagem tem (`docker run --rm --entrypoint sh <image> -c "command -v curl wget bash"`). Ordem: `curl` -> `wget` -> `bash -c '</dev/tcp/127.0.0.1/8080'` -> sem healthcheck, com `service_started` e espera no entrypoint.
- `Dockerfile.dev`: multi-stage (build do frontend; `worker-build --release --features dev-auth`; runtime `node:22-bookworm-slim` + `wrangler`). O entrypoint passa variáveis com `--var`, usa `--ip 0.0.0.0`, `--persist-to /data/storage` e `--test-scheduled`. Healthcheck em `/api/health` usando `node`.
- `wrangler.toml`: assets `../frontend-vue/dist`, `not_found_handling = "single-page-application"`, `run_worker_first = ["/api/*"]`, Cron diário, binding R2 `STORAGE`. CSP dos assets em `frontend-vue/public/_headers`.
- `tools` (profile `tools`, `Dockerfile.tools`): Rust stable, target `wasm32-unknown-unknown`, `clippy`, `llvm-tools-preview`, `cargo-llvm-cov`, `worker-build`, Node 22 e Playwright com browsers (mesma versão do `@playwright/test`). Volumes nomeados para registry, `target` e `node_modules`. Usa `network_mode: "service:app"`: o browser acessa `http://localhost:8787` (contexto seguro para Web Crypto e Service Worker) e o `sqld` continua resolvido pelo nome.
- Uso: `docker compose --profile tools run --rm tools <comando>`. Nenhuma ferramenta é instalada no host.

### Endpoints por capability
| Capability | Endpoints |
| --- | --- |
| fundacao/auth | `GET /api/health`, `GET /api/auth/me`, `POST /api/auth/logout`, `GET /api/auth/dev-usuarios` (só `dev-auth`), `POST /api/auth/convites` e `POST /api/auth/convites/aceitar` (501 sem `prod-cloud`) |
| membros | `GET/POST /api/membros`, `GET/PUT /api/membros/{id}`, `POST .../inativacao`, `POST .../reativacao`, `POST .../anonimizacao`, `GET .../exportacao-lgpd` |
| ebd | `GET/POST /api/ebd/classes`, `GET/PUT .../{id}`, `PUT/DELETE .../{id}/matriculas/{membroId}`, `GET .../{id}/chamadas`, `GET/PUT .../{id}/chamadas/{data}`, `GET /api/ebd/offline-pacote` |
| escalas | `GET/POST /api/cultos`, `PUT/DELETE /api/cultos/{id}`, `GET/POST /api/cultos/{id}/escalas`, `PUT/DELETE /api/escalas/{id}`, `POST /api/escalas/{id}/substituicao`, `GET /api/escalas/offline-pacote`, `GET/PUT/DELETE /api/ministerios/{nome}/{lideres\|membros}/{membroId}` |
| celulas | `GET/POST /api/celulas`, `GET/PUT /api/celulas/{id}`, `PUT/DELETE .../{id}/membros/{membroId}`, `GET/POST .../{id}/reunioes`, `PUT .../reunioes/{reuniaoId}` |
| financeiro | `GET /api/financeiro/fundos`, `GET/POST /api/financeiro/lancamentos`, `POST .../{id}/estorno`, `POST /api/financeiro/comprovantes/url-upload`, `GET .../lancamentos/{id}/comprovante`, `GET/POST/PUT /api/financeiro/compromissos`, `GET /api/financeiro/ofertas-ebd`, `POST .../{id}/confirmacao`, `GET/POST /api/financeiro/fechamentos`, `GET /api/financeiro/balancete?competencia=` |
| importacao | `POST /api/importacao/lote` |

## Decisões assumidas

### Vínculos e RBAC
- **D1 Vínculos ausentes:** `celula_membros`, `ministerio_lideres`, `ministerio_membros` na `0003`. "Sua Turma" = `ebd_classes.professor_id` + `ebd_matriculas`; "Sua Célula" = `celulas.lider_id` + `celula_membros`; "Seu Min." = `ministerio_lideres`; "Sua Equipe" = `ministerio_membros` dos ministérios liderados. Ministério continua texto (sem catálogo), com trim e comparação sem caixa.
- **D2 Próprio:** todo perfil autenticado vê e exporta o próprio cadastro, inclusive CPF/telefone (direito do titular).
- **D3 Escalonamento:** somente Admin define ou altera `perfil` diferente de `Membro`, ou edita um Admin. Ninguém inativa ou anonimiza a si mesmo nem o último Admin.
- **D4 Um perfil por usuário**, conforme o schema.
- **D5 Dados básicos:** perfis com escopo restrito recebem `id`, `nome_completo`, `nome_exibicao`, `perfil`, `vinculo`, `ativo`. E-mail somente para Admin, Secretaria e o titular.
- **D6 Lacunas da matriz:** cultos são criados por Admin/Secretaria; LiderMinisterio gerencia itens do próprio ministério e marca `confirmado`. Vínculos de ministério e célula são geridos por Admin/Secretaria. Células são visíveis a Admin, Secretaria e ao líder. Secretaria vê balancete e fundos, sem lançamentos individuais.

### Auth e sessão
- **D7 Dev-auth:** precedência: headers `X-Dev-*`; `perfil` do banco quando só o usuário é informado; env. `/api/auth/me` cria ou reutiliza uma linha real em `sessoes`, para o fluxo de chave funcionar. A tela de acesso em dev lista os usuários fictícios (o mockup mostra senha; o PRD proíbe).
- **D8 Chave offline:** o renovo preserva a chave. Um novo login dentro de `device_expires_at` copia `indexeddb_key_b64` da sessão anterior do aparelho (cookie; em dev, do usuário) antes da limpeza, para não perder a Outbox. Logout apaga a linha e os dados locais.
- **D9 Sessão:** `sessoes.id` = SHA-256 do token do cookie. Expiração deslizante `min(now+30min, device_expires_at)`.
- **D10 Fase 7:** feature Cargo `prod-cloud` (desligada) reserva Auth0, R2 SigV4 e SMTP. Convites têm use cases testados com fakes. Build sem `dev-auth` responde 401 em rotas protegidas.

### Membros e LGPD
- **D11 Situação:** coluna `vinculo` para distinguir visitante (retenção 180 dias) de membro/congregado (730 dias). Sem `data_nascimento` nem família (fora do schema do PRD).
- **D12 CPF** em texto, conforme o `CHECK` do schema; mascarado nas listas; único por igreja. O PRD não define criptografia em repouso.
- **D13 Auditoria:** o `GET` da ficha que retorna CPF ou telefone grava auditoria na mesma transação da leitura. Falha na auditoria = nenhum dado. A exportação também audita.
- **D14 Anonimização:** além dos campos do PRD, anula `auth0_sub` e `data_batismo`, remove sessões, convites e vínculos atuais. Chamadas, presenças e lançamentos permanecem. Consentimento é mantido como evidência.
- **D15 Consentimento:** versão vigente é a constante `1.0`.

### EBD
- **D16 LWW:** o payload envia `updated_at` por presença e por campo numérico; `ebd_chamada_campos` guarda o instante por campo. Instante futuro é limitado ao relógio do servidor. Empate mantém o gravado.
- **D17 Oferta:** `> 0` cria ou atualiza a pendência; `0` remove pendência `PENDENTE`. Se `CONFIRMADA`, a oferta não muda, os demais campos são aplicados e a resposta traz `WARN_OFERTA_JA_CONFIRMADA`.
- **D18 Confirmação:** o lançamento usa a competência do dia da confirmação (regime de caixa), fundo `GERAL`, categoria `OFERTA_EBD`.
- **D19 Data da aula:** qualquer data não futura; domingo não é imposto.

### Escalas e células
- **D20 Conflito:** mesmo membro em cultos da mesma data com intervalos `[inicio, fim)` sobrepostos, inclusive o mesmo culto. `fim > inicio`; culto não cruza meia-noite. Inserção condicional evita corrida.
- **D21 Reunião de célula:** uma por célula e data; correção via `PUT`. Oferta da célula é informativa e não gera lançamento. `pedidos_oracao` visível a Admin, Secretaria e líder.

### Financeiro
- **D22 Imutabilidade** reforçada por triggers. Estorno é integral, único por lançamento e nunca de outro estorno. Conta na competência do estorno, com sinal inverso ao do original.
- **D23 Competência:** informada pelo cliente, padrão o mês atual em `America/Sao_Paulo` (offset fixo -03:00); futura é rejeitada. Fechamento aceita mês atual ou passado, sem exigir sequência e sem reabertura.
- **D24 Missões:** fórmula literal do PRD sobre a arrecadação do mês; o saldo acumulado não abate meses seguintes automaticamente. Fechar não cria lançamentos; a Tesouraria lança o repasse como `SAIDA`. Totais extras são recalculados dos lançamentos imutáveis e do fechamento.
- **D25 Anexo** somente na criação do lançamento (upload antes), porque `UPDATE` é proibido. Tipos PDF, JPEG, PNG; máx. 5 MB.
- **D26 Storage local:** WASM não grava em disco. `LocalDiskStorageAdapter` assina URLs HMAC de 5 min para `/api/_local-storage/{key}` (mesma origem, só em dev), que grava no R2 simulado do `wrangler dev`, persistido no volume. O segredo é `STORAGE_SIGNING_SECRET`, gerado no entrypoint quando ausente.

### Importação
- **D27 Consentimento legado:** linha sem `consentimento_em` é rejeitada. `perfil` importado é sempre `Membro`.
- **D28 Lotes:** até 50 registros, atômicos, idempotentes por `(import_id, lote_seq)` com hash. CPF já existente é ignorado e contado; CPF repetido dentro do lote rejeita o lote.
- **D29 Saldos:** lançamentos com categoria `SALDO_INICIAL`; segundo saldo para o mesmo fundo e competência é rejeitado.
- **D30 Libs:** `papaparse` e `read-excel-file` dentro do Web Worker (o pacote `xlsx` do npm está desatualizado). Máx. 5 MB e 5.000 linhas.

### Plataforma, UI e qualidade
- **D31 Idempotência:** obrigatória na chamada EBD, lançamento, estorno e lote; opcional nas demais mutações. Claim com `status_code=102` antes do handler; repetição devolve a resposta salva; corpo diferente = 422; 5xx libera a chave; TTL 7 dias.
- **D32 PDF:** CSS de impressão + "Salvar como PDF" do navegador (folha EBD A4, escalas, balancete, exportação LGPD). Sem lib de PDF.
- **D33 PWA:** Service Worker precacheia somente o app shell. `/api` nunca entra no cache do SW; dados offline ficam no IndexedDB cifrado.
- **D34 Seeds:** `0002` cria os fundos e o Admin fictício (não há tabela de igrejas; `church_id` é constante). `scripts/seed-demo.mjs` cria dados fictícios idempotentes: um usuário por perfil, nomes "Pessoa Exemplo N", e-mails `@example.com`, telefones `000000000NN`, CPFs sintéticos de prefixo `000`.
- **D35 Nome do crate:** pacote `core` com `[lib] name = "genova_core"`, para manter o gate `-p core` sem colidir com o `core` do Rust.
- **D36 SQL na camada core:** repositórios ficam em `core/infrastructure/sql` (testáveis com `FakeDb`). `worker/tests` os executa contra `sqld` real; cada teste usa um `church_id` próprio.
- **D37 Início:** tela simples com atalhos; dashboard e gráficos ficam fora (não exigidos pelo PRD).
- **D38 Evidências:** `docs/11.0.0/evidencias/<modulo>-<tela>-{desktop,mobile}.png` e `quality-gates.md`.

## Risks & Mitigations
- **100% de linhas com SQL e async em `core`** -> fakes compartilhados criados na Fase 1; cada fase fecha o próprio gate de cobertura.
- **Imagem `libsql-server:latest` muda** -> registrar o digest validado em `quality-gates.md`.
- **Versões de `worker`, `worker-build` e `wrangler` incompatíveis** -> fixar versões e commitar `Cargo.lock` e `package-lock.json` na Fase 1.
- **Bind mount no Windows lento ou com CRLF** -> volumes nomeados e `.gitattributes`.
- **Cargo recusa o nome `core`** -> renomear para `genova-core`, ajustar o gate e registrar aqui.
- **Pipeline Hrana sem atomicidade** -> teste de integração de rollback na Fase 1.
- **Perda de Outbox por expiração ou logout** -> D8, bloqueio de logout e itens com falha mantidos visíveis.
- **PII em campos livres imutáveis (`descricao`, `pedidos_oracao`)** -> aviso na UI para não informar dados pessoais; risco residual aceito.
- **Dev-auth exposto** -> trava `APP_ENV`, bind em loopback e rota `dev-usuarios` fora do build sem a feature.

## Implementação da Fase 1 (backend e Docker)

### Decisões novas
- **D39 Nome do crate worker:** pacote `genova-worker`. O nome `worker` colide com o crate `worker-rs` e torna `-p worker` ambíguo. Onde este design e o PRD escrevem `-p worker`, use `-p genova-worker`. O pacote `core` (D35) compila sem renomear.
- **D40 Features só no composition root:** `dev-auth` e `prod-cloud` existem apenas em `genova-worker`. O `core` recebe `AppConfig.dev_auth: Option<_>` e `AppState.mailer: Option<_>`. Sem `dev-auth`, o valor é `None` em tempo de compilação. `mailer = None` produz 501 nos convites.
- **D41 Worker só em wasm32:** o adaptador tem `#![cfg(target_arch = "wasm32")]`. O clippy precisa de uma segunda execução com `--target wasm32-unknown-unknown`.
- **D42 Banco de teste:** serviço `sqld-test` (profile `tools`, `tmpfs`, sem porta no host). `TEST_TURSO_URL=http://sqld-test:8080`. Os testes de integração rodam o `App` do `core` com `HranaDb` real e transport `reqwest`. `migrations_it` recria o banco de teste.
- **D43 Suite única no core:** `crates/core/tests/suite/main.rs`. Cada fase adiciona `mod <modulo>;`. Vários binários de teste fazem o `llvm-cov` contar linhas cobertas como não cobertas.
- **D44 Healthcheck do `sqld`:** a imagem não tem `curl`, `wget` nem `bash`. O healthcheck usa `perl` (`IO::Socket`). Digest validado: `sha256:6dd3eb276d9d3604e4a48ac4a999a2e267814732d57d7e94c04ba71482333a67`.
- **D45 Matriz:** ações além do PRD §5: `Sessao` (todos, próprio), `ConviteCriar` (Admin, Secretaria), `EbdConsultar` (Admin, Secretaria, Professor: sua turma), `CelulaConsultar`, `CultoGerenciar`, `VinculoGerenciar`, `FinanceiroVerLancamentos` (Admin, Tesouraria), `Importar` (rota), `ImportarMembros` e `ImportarSaldos` (checados no handler por tipo). `MembroVerSensivel` e `MembroExportarLgpd` são `Proprio` para os perfis sem acesso global (D2).
- **D46 Sessões no Cron:** a rotina apaga somente sessões com `device_expires_at` vencido, para não perder a chave offline (D8). O login apaga as expiradas do usuário depois de copiar a chave, na mesma transação. A renovação grava somente quando avança mais de 60 s.
- **D47 Idempotência:** `idempotency_keys` não tem `church_id`; o isolamento é por `user_id`. O hash cobre método, caminho e corpo. Resposta 4xx é salva; 5xx libera a chave. Rotas `POST/PUT/DELETE` protegidas nascem com `Idem::Optional`.
- **D48 Origin:** quando presente, o host de `Origin` deve ser igual ao header `Host`. Corpo não vazio exige `application/json` (exceto rota `raw_body`); violação responde 400 `ERR_JSON_INVALIDO`.
- **D49 Timestamps:** formato canônico `YYYY-MM-DDTHH:MM:SSZ` (`fmt_utc`), comparável como texto.
- **D50 Health:** `/api/health` executa `SELECT 1`; responde 503 sem banco.
- **D51 Versões fixadas:** Rust 1.100.1, `worker`/`worker-build` 0.9.0, `wrangler` 4.173.1, `cargo-llvm-cov` 0.9.4, Playwright 1.66.0 (usar a mesma em `@playwright/test`).
- **D52 `wrangler.toml`:** sem `[build]`; `worker-build` roda no `Dockerfile.dev`. `run_worker_first` inclui `/__scheduled` para testar o Cron localmente.

### Contrato com o frontend
- `Dockerfile.dev`, estágio `frontend`: com `frontend-vue/package.json`, executa `npm ci && npm run build` e copia `frontend-vue/dist`. Exige `package-lock.json`. Sem `package.json`, publica `placeholder/index.html` e `public/_headers`. Depois de criar o app Vite, apague `frontend-vue/placeholder/`.
- CSP dos assets: `frontend-vue/public/_headers` (`style-src 'self'`, sem estilo inline).
- `GET /api/auth/me` -> `{ usuario: { id, nome_exibicao }, perfil, permissoes: [{ acao, escopo }], indexeddb_key_b64, expires_at, device_expires_at }`. `permissoes` omite `Negado`. `acao` é o nome da variante de `Acao` (`MembroListar`).
- `GET /api/auth/dev-usuarios` -> `{ items: [{ id, nome_exibicao, perfil }] }`. Headers dev: `X-Dev-User-Id`, `X-Dev-Profile`.
- `POST /api/auth/logout` -> 204.
- E2E: o service `tools` compartilha a rede do `app` (`http://localhost:8787`). Dados: `docker compose exec app node scripts/seed-demo.mjs` (ou `SEED_DEMO=true`).

### Como um módulo entra no backend
1. `presentation/<modulo>/routes.rs`: `register()` com `r.get/post/put/delete(padrao, Acao, handler)`; `.idempotency(Idem::Required)` quando obrigatório.
2. Handler: `fn x(i: HandlerInput<'_>) -> HandlerFuture<'_> { Box::pin(async move { ... }) }`; filtrar por `i.ctx.church_id` e `i.escopo`; fora do escopo = 404.
3. SQL em `infrastructure/sql/<modulo>.rs` (`Stmt::new(..).bind(..)`); escrita composta usa `DbPort::transaction`.
4. Rotina diária: implementar `application/<modulo>::rotina_diaria` (já chamada para `membros` e `financeiro`).
5. Testes: `crates/core/tests/suite/<modulo>.rs` com `testing::fakes()`; `crates/worker/tests/<modulo>_it.rs` com `common::Igreja`.

## Implementação da Fase 1 (frontend e Playwright)

### Decisões novas
- **D53 Versões:** Vue 3.5, `vue-router` 4, `vue-i18n` 11 (compilação JIT, compatível com a CSP sem `unsafe-eval`), Vite 7, Tailwind 4, Vitest 3, TypeScript 5.9 (o TypeScript 7 nativo foi evitado: compatibilidade com `vue-tsc` não verificada). Tailwind 4 declara os tokens em `@theme` (`app/styles.css`), que já gera CSS variables; a classe `.hc` as sobrescreve. Tokens extras: `on-brand`, `topbar`, `on-green`, `green-active`, `danger-soft`.
- **D54 Fonte:** Inter variável (subset latin) hospedada na própria aplicação (`@fontsource-variable/inter`), por causa da CSP e do uso offline.
- **D55 Navegação no celular:** barra inferior com os 4 primeiros itens permitidos e o botão "Mais", que abre o drawer (menu completo e "Sair", com focus trap e `Esc`). Une o drawer do design à navegação inferior do mockup. Sino e busca do mockup ficam fora: não há função.
- **D56 Acesso dev:** o usuário escolhido fica em `localStorage` (`genova.devUserId`) e vai em `X-Dev-User-Id`. Sem escolha, a aplicação mostra a tela de acesso e não chama `/auth/me`; assim o `DEV_AUTH_USER_ID` do ambiente não entra sozinho e o "Sair" funciona.
- **D57 Módulos `acesso` e `inicio`:** telas de acesso, bloqueio, acesso negado e Início são módulos, com MVVM e cobertura iguais aos demais.
- **D58 Placeholders:** `membros`, `ebd`, `escalas`, `celulas`, `financeiro` e `importacao` têm página "Disponível em breve", para menu por perfil e acesso negado já funcionarem. Ações das rotas: `MembroListar`, `EbdConsultar`, `EscalaConsultar`, `CelulaConsultar`, `FinanceiroVerBalancete`, `Importar`.
- **D59 Outbox:** cada item guarda `userId` em claro. `list`, `count` e `flush` consideram somente o usuário atual, para um novo login no aparelho não enviar itens de outra pessoa. Item recusado (4xx) fica `falhou`; rede, 401, 5xx e `ERR_IDEMPOTENCY_EM_ANDAMENTO` mantêm `pendente` e param o envio. Itens `falhou` também bloqueiam o logout; a UI de repetir/descartar (`retry`/`discard`) entra com a EBD.
- **D60 Service Worker:** escrito à mão (`infrastructure/pwa/sw.template.js`); o Vite injeta a lista do app shell. O shell é cacheado como `/`, porque o servidor de assets redireciona `/index.html` e uma resposta redirecionada não atende navegação.
- **D61 Início:** somente dados reais (`/auth/me` e `/health`): saudação, atalhos permitidos, sessão e situação do sistema. Sem contadores ou avisos até existir endpoint.
- **D62 E2E:** `e2e/` tem `package.json` próprio (volume `e2e_node_modules`). O `globalSetup` roda `seed-demo.mjs` contra `sqld:8080`. Evidências: `NN-<modulo>-<tela>-{desktop,mobile}.png`, com `NN` = número da fase (substitui o nome de D38).
- **D63 Lint:** ESLint 9 com `eslint-plugin-vue` e `eslint-plugin-vuejs-accessibility` (`npm run lint`).

### Como adicionar um módulo no frontend
Edite somente `frontend-vue/src/modules/<id>/`. Nenhum arquivo central muda: rotas, menu, atalhos do Início e traduções são descobertos por `import.meta.glob`.

1. `index.ts`: exporte um `AppModule` (`shared/types/module.ts`). Cada rota tem `meta.titleKey` e `meta.acao`. O item de menu tem `to`, `labelKey`, `descriptionKey`, `icon`, `order` e `acao`. O módulo provisório já existe: troque o `component`.
2. `i18n/pt-BR.json`: chaves sem a raiz; o registry as publica sob `<id>.` (ex.: `membros.title`). Código de erro ou de campo novo vai em `shared/i18n/pt-BR.json` (`errors.ERR_...`).
3. `repository/<x>.repository.ts`: interface e fábrica sobre `api` (`shared/http/apiClient.ts`). Caminhos sem `/api`. Mutação idempotente: `api.post(path, body, { idempotencyKey: true })`. Listas usam `Page<T>`.
4. `use-cases/*.ts`: funções puras que recebem dependências. `viewmodels/*.viewmodel.ts`: estado e anúncios (`announce`), recebendo `Tradutor` e navegação por parâmetro. `views/*.page.vue`: somente marcação e bindings.
5. Componentes: `PageHeader` (h1 obrigatório e ação primária no slot), `Card`, `DataTable` (slot `cell-<key>`) com `Pagination`, `FormField` (`v-slot="attrs"` + `v-bind="attrs"`; depois do submit chame `focarPrimeiroInvalido`), `Modal`, `Drawer`, `Tabs`, `StatusTag`, `EmptyState`, `Avatar`, `AppButton`, `AppIcon` (ícone novo em `atoms/icons.ts`).
6. Permissão: `session.pode(acao)` para exibir ações e `session.escopo(acao)` para o alcance. O backend continua sendo a autoridade.
7. Erros: `mensagemDeErro(e, te)` e `errosDeCampo(e, te)` (`shared/helpers/errors.ts`). Formatação: `formatarCentavos`, `formatarData`, `formatarDataHora`.
8. Offline: `encryptedCache.put/get` e `outbox.enqueue(tipo, { method, path, body })` (`infrastructure/offline`). O `AppShell` sincroniza ao abrir e no evento `online`.
9. Estilo: somente classes Tailwind com os tokens. Atributo `style` é bloqueado pela CSP. Alvo de toque mínimo `min-h-11`.
10. Testes: `*.spec.ts` ao lado do código, com 100% em `viewmodels`, `use-cases` e `shared/helpers`; fakes em `src/testing/fakes.ts`. E2E em `e2e/specs/<id>.spec.ts` usando `entrar`, `abrirMenu`, `axe` e `capturar` de `fixtures/test.ts`.

### Comandos dos gates (frontend)
```sh
docker compose up -d --build
docker compose --profile tools run --rm -w /workspace/frontend-vue tools sh -c "npm ci && npm run type-check && npm run lint && npm run test:unit -- --coverage"
docker compose --profile tools run --rm -w /workspace/e2e tools sh -c "npm ci && npx playwright test"
```

## Implementação da Fase 2 (membros e LGPD)

### Decisões novas
- **D64 Acesso dev:** `GET /api/auth/dev-usuarios` devolve um membro ativo por perfil (o de menor `id`, ou seja, o do seed). Antes listava todos, e os membros fictícios novos lotavam a tela de acesso e tornavam o E2E ambíguo.
- **D65 Consentimento:** o cadastro envia `consentimento_lgpd_versao: "1.0"`; o servidor grava o instante. Versão ausente ou diferente responde 422 `ERR_CONSENTIMENTO_OBRIGATORIO`. A edição não altera o consentimento.
- **D66 Lista:** filtros `q`, `situacao=ativos|inativos|todos` e `vinculo`. A busca por e-mail existe somente para Admin e Secretaria, para não revelar e-mails a outros perfis. O próprio registro sempre aparece nos escopos restritos. E-mail e CPF mascarado só para Admin e Secretaria (Tesouraria recebe dados básicos, D5).
- **D67 Ficha e auditoria:** a ficha é completa quando `MembroVerSensivel` é `Global` ou o alvo é o próprio usuário. Leitura, auditoria e vínculos rodam na mesma transação. A auditoria só grava quando há CPF ou telefone. A exportação sempre grava `exportacao_lgpd`.
- **D68 Proteções:** somente Admin altera qualquer `perfil`. A regra do último Admin é uma condição do próprio `UPDATE`, sem corrida. Inativar um inativo não recalcula a retenção. A anonimização remove também as matrículas da EBD (vínculo atual). A rotina diária anonimiza `retencao_ate < agora` em uma única transação (1 subrequest).
- **D69 Validação:** telefone gravado somente com dígitos (10 a 13, com DDD). Códigos novos por campo: `ERR_NOME_INVALIDO`, `ERR_NOME_EXIBICAO_INVALIDO`, `ERR_TELEFONE_INVALIDO`, `ERR_DATA_BATISMO_INVALIDA`, `ERR_PERFIL_INVALIDO`, `ERR_VINCULO_INVALIDO`.
- **D70 Telas:** o perfil do membro (mockup, tela 4) é a própria ficha, aberta por "Meu cadastro" na lista, sem item novo no menu. As abas são "Dados", "Vínculos" e "Privacidade": não há família no schema (D11), e o histórico sai pela exportação auditada. Perfis restritos veem a ficha básica sem abas.

## Implementação da Fase 3 (EBD online e offline)

### Decisões novas
- **D71 Acesso:** os `GET` da EBD exigem `EbdConsultar`. O `PUT` da chamada e o `GET /api/ebd/offline-pacote` exigem `EbdRegistrarChamada`. O professor vê somente as próprias classes ativas. Quem gerencia vê as inativas pela opção "Mostrar classes inativas".
- **D72 Professor e alunos:** qualquer membro ativo pode ser professor. A tela lista primeiro o perfil `ProfessorEBD` e avisa que o perfil é necessário para registrar a chamada no próprio celular. Alunos inativos não aparecem. Presença exige matrícula vigente (`ERR_ALUNO_NAO_MATRICULADO`).
- **D73 Instantes em milissegundos:** o LWW da EBD usa `YYYY-MM-DDTHH:MM:SS.mmmZ` (exceção à D49), porque duas marcações podem ocorrer no mesmo segundo. O cliente grava `max(agora, último visto + 1 ms)`. O servidor limita instantes futuros ao próprio relógio. Risco aceito: um aparelho com relógio atrasado perde a disputa.
- **D74 Snapshot completo:** o envio leva todos os alunos. Aluno nunca marcado vai como ausente no instante `1970-01-01`, e perde para qualquer marcação real. Campo numérico vai somente quando informado. Por isso, um novo salvamento substitui os itens recusados da mesma classe e data.
- **D75 Caminho único:** todo salvamento passa pela Outbox, também on-line. A chave de idempotência nasce antes da fila. Recusa 4xx imediata volta para o formulário e o item é descartado. Recusa em segundo plano fica como "Falha no envio", com abrir, tentar de novo e descartar (conclui a pendência de tela da D59).
- **D76 Outbox:** ganha `onSent` (atualiza o cache antes de apagar o item), `detalhes()` (lista decifrada) e releitura da fila durante o envio.
- **D77 Sincronização:** `AppModule.sincronizar` permite que o módulo rode antes do flush quando o app abre ou volta a ficar on-line. A EBD usa o hook para baixar o pacote offline (chamadas dos últimos 35 dias) de quem tem `EbdRegistrarChamada`.
- **D78 Oferta:** valor maior que zero cria ou atualiza a oferta `PENDENTE`; zero apaga a pendente. Oferta `CONFIRMADA` não muda, e o envio devolve `WARN_OFERTA_JA_CONFIRMADA` somente se o valor enviado for diferente.
- **D79 Folha A4:** folha em branco para preenchimento à mão, impressa pelo navegador (D32), com alunos, cinco linhas de visitantes, totais e assinatura.

## Implementação da Fase 4 (escalas e células)

### Decisões novas
- **D80 Conflito atômico:** a regra de sobreposição é condição da própria escrita (escalar, substituir e mudar o horário do culto). Duas gravações concorrentes não criam conflito. A recusa é 409 `ERR_CONFLITO_ESCALA` com `pessoa`, `culto`, `ministerio` e horários. Horários adjacentes não conflitam.
- **D81 Sem traits de repositório:** escalas e células têm uma única implementação; os use cases usam `SqlEscalaRepository` e `SqlCelulaRepository` direto. Os testes usam o `FakeDb` no `DbPort`.
- **D82 Endpoints extras:** `GET /api/cultos/{id}/candidatos?ministerio=` (marca equipe e quem já está no horário), `GET /api/ministerios` (o líder vê somente os seus) e `PUT|DELETE /api/ministerios/{nome}/{lideres|membros}/{membro_id}`. `GET /api/cultos?periodo=proximos|anteriores` já traz os itens. O nome do ministério no caminho é percent-decoded.
- **D83 Escopo do líder:** os candidatos do líder são a equipe do ministério e ele próprio. O servidor não restringe quem o líder escala, somente o ministério.
- **D84 Offline:** somente a consulta de escalas funciona sem rede, em modo leitura. O pacote cifrado leva os cultos desde hoje-7 (máximo 60), sem contato nem CPF. Todos os perfis baixam o pacote ao abrir o app e ao consultar. Células são somente on-line.
- **D85 Uso simples:** o culto novo abre direto na montagem da escala. A reunião sugere a data do último encontro. A data já registrada abre a correção, inclusive quando outra pessoa registrou antes (409). Oferta da reunião não gera lançamento (D21).
- **D86 Acesso a células:** o líder vê somente as células que lidera (outras respondem 404). Cadastro e participantes são de Admin e Secretaria. Célula inativa não recebe reunião (`ERR_CELULA_INATIVA`). O líder cadastrado precisa ser membro ativo. A lista esconde os grupos inativos; quem gerencia os vê por "Mostrar grupos inativos".
- **D87 Reuso:** `Contador`, `comReserva`, a busca de pessoas, a lista de membros e a formatação de valores foram movidos de EBD para `shared`.

## Implementação da Fase 5 (financeiro)

- **D88 Mês fechado:** `ERR_COMPETENCIA_FECHADA` responde 409 (spec). `ERR_LANCAMENTO_IMUTAVEL` continua 422. Competência futura é recusada. A competência padrão é o mês atual em `America/Sao_Paulo`.
- **D89 Hash do comprovante (contrato de porta):** `FileStoragePort` ganhou `sha256`. O lançamento aceita o anexo somente se a chave está no prefixo da igreja e tamanho, tipo e SHA-256 conferem. O adapter R2 responde indisponível.
- **D90 RBAC:** fundos, balancete e fechamentos exigem `FinanceiroVerBalancete`. Lançamentos e compromissos exigem `FinanceiroVerLancamentos` (Secretaria vê somente totais). Gravar compromisso exige `FinanceiroLancar`.
- **D91 Oferta EBD:** a confirmação envia o `valor_centavos` conferido. Valor diferente do gravado responde 409 `ERR_OFERTA_ALTERADA`. A entrada usa categoria `OFERTA_EBD`, Fundo Geral, mês atual e descrição "Oferta EBD - classe - data".
- **D92 Repasse missionário:** arrecadado é a entrada líquida dos fundos com `compoe_base_missoes = 1`, sem `SALDO_INICIAL`. Complemento é `max(0, compromissos - arrecadado)`. Mês fechado usa o total de compromissos gravado no fechamento.
- **D93 Fechamento:** totais líquidos de estornos, calculados no próprio `INSERT`. Não há reabertura. O mês atual pode ser fechado, com aviso na confirmação.
- **D94 Estorno:** copia fundo, categoria e contribuinte. A justificativa vira a descrição. Entra no mês atual, mesmo que o original esteja em mês fechado. Com o mês atual fechado, o estorno espera o mês seguinte.
- **D95 Órfãos:** a rotina diária apaga comprovantes sem lançamento com mais de 24 h, no máximo 40 por execução.
- **D96 Uso simples:** categoria é texto livre com sugestões. Contribuinte é opcional, somente em entrada. O fundo começa em Geral. A lista de ofertas mostra 5 e o botão "Ver todas". O celular mostra o balancete por fundo em blocos; computador e papel usam tabela.
- **D97 Somente on-line:** ações financeiras não usam a Outbox. Sem rede, a tela avisa e desabilita os botões. O reenvio do mesmo conteúdo reaproveita a chave de idempotência.
- **D98 Leitura durante troca de filtro:** mês ou filtro trocado durante uma leitura é relido. O fechamento usa sempre o mês mostrado na tela.

## Implementação da Fase 6 (importação de legado)

### Decisões novas
- **D99 Contrato do lote:** `POST /api/importacao/lote` recebe `{ import_id (UUID v7), lote_seq (1..100), tipo: MEMBROS|SALDOS, registros: [{ linha, ... }] }` e responde `200 { lote_seq, inseridos, ignorados }`. Recusa de regra traz `params.linha` e, na validação, `fields[{ field, code, params: { linha } }]`. A permissão por tipo é conferida no caso de uso, antes de qualquer leitura.
- **D100 Idempotência em duas camadas:** `(import_id, lote_seq)` com SHA-256 do tipo e dos registros garante o lote. O registro em `importacao_lotes` faz parte da mesma transação. A `Idempotency-Key` continua obrigatória (D31), mas o cliente gera uma nova por tentativa, para um 4xx salvo não impedir a retomada. Conteúdo diferente responde 422 `ERR_LOTE_DIVERGENTE`.
- **D101 Colunas:** membros exigem `nome_completo` e `consentimento_em`; aceitam `nome_exibicao` (padrão: primeiro nome), `cpf`, `telefone`, `email`, `data_batismo`, `vinculo`. `perfil` e colunas desconhecidas são ignoradas. O consentimento legado grava a data informada às `12:00Z` com versão `1.0`. Datas aceitam `AAAA-MM-DD` e `DD/MM/AAAA`.
- **D102 Arquivos:** CSV em UTF-8 ou Windows-1252, separador definido pelo cabeçalho. XLSX usa somente a primeira planilha, com `read-excel-file/universal-single-thread`: as outras variantes criam workers `blob:`, bloqueados pela CSP. Modelos estáticos em `public/modelos/`.
- **D103 Saldos:** colunas `fundo` (código), `competencia`, `valor` (reais) e `descricao` opcional. Geram `ENTRADA` com categoria `SALDO_INICIAL`; saldo negativo ou zero fica fora. A competência é obrigatória. Saldo estornado não conta como duplicado. Duplicado responde 409 `ERR_SALDO_JA_INFORMADO` e mês fechado 409 `ERR_COMPETENCIA_FECHADA`; o `CHECK` de `importacao_lotes.inseridos` desfaz a transação se um saldo concorrente aparecer.
- **D104 Retomada:** o `import_id` fica em `localStorage` sob a impressão digital (SHA-256) do tipo e do arquivo até a conclusão, sem dado pessoal. Recarregar a página e escolher o mesmo arquivo não duplica. Reimportar um arquivo já concluído gera novo `import_id`: linhas sem CPF duplicam (risco aceito; a conferência avisa quantas são).
- **D105 Conferência:** o worker valida no navegador e o servidor revalida tudo. Linhas rejeitadas não bloqueiam as válidas; nada é enviado antes do botão "Importar linhas válidas". CPF repetido (ou fundo e mês repetidos) vale somente na primeira ocorrência.
- **D106 Dependências:** `papaparse` e `read-excel-file` não têm vulnerabilidade conhecida (`npm audit --omit=dev` limpo). O `npm audit` completo aponta falhas em ferramentas de teste já existentes (`vitest`, `@vue/test-utils`); a correção exige o `vitest` 5 e fica para uma tarefa própria.

## Fechamento (grupos 7 e 8)

Decisões tomadas sem consulta, na revisão final.

- **D107 Comprovante de escrita única:** a URL de envio valia 5 minutos depois do lançamento e permitia trocar o arquivo anexado. O upload local recusa chave existente (409 `ERR_ARQUIVO_JA_ENVIADO`). O adapter R2 da Fase 7 precisa garantir o mesmo.
- **D108 Competência do estorno:** o estorno não pode entrar em mês anterior ao do original (422 `ERR_COMPETENCIA_INVALIDA`), conforme o PRD E3 ("competência aberta seguinte").
- **D109 `npm audit` zerado:** `vitest` e `@vitest/coverage-v8` 5, mais `overrides` de `glob` e `editorconfig` para o `js-beautify` do `@vue/test-utils`. Substitui a pendência da D106. A contagem de cobertura do vitest 5 é mais estrita; três testes foram acrescentados.
- **D110 E2E com banco limpo:** `E2E_RESET=1` recria o banco antes de cada teste (`scripts/reset-db.mjs`, que recusa banco não local). Os nomes criados ficam sem sufixo aleatório e as capturas são reproduzíveis. Sem a variável, o banco é preservado.
- **D111 Quality gates:** `scripts/quality-gates.sh` roda no host e usa só Docker. Apaga os volumes de dados deste compose; `--do-zero` apaga também os caches. A ordem sobe a aplicação primeiro, porque o service `tools` usa a rede dela. Acrescenta `cargo fmt`, clippy wasm32 nas três combinações de features, lint e `npm audit`.
- **D112 Idioma nas capturas:** campos nativos de hora seguem o idioma do processo do Chromium. O Playwright passa `--lang=pt-BR` e `LANG`/`LANGUAGE`.
- **D113 CSV e fórmula:** a aplicação não exporta CSV nem planilha. Não há vetor de injeção de fórmula. Quem acrescentar exportação deve prefixar células iniciadas por `=`, `+`, `-` ou `@`.
- **D114 Status do PRD:** o PRD permanece sem `Implementada`, porque inclui a Fase 7. A task 8.4 fica aberta.
- **D115 Seed:** a aula de demonstração tem presenças, para o histórico não mostrar oferta com zero alunos.

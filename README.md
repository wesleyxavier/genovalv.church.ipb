# Genova Church

Sistema de Gestão Eclesiástica para uma comunidade de cerca de 300 membros: acesso por convite, membros e LGPD, comunicados, eventos, EBD (com chamada offline), escalas de culto, células, financeiro e repasses missionários, importação de legado e administração.

Estado: Fases 1 a 6 do [PRD v11.0](docs/11.0.0/prd/genova-church.md) e as telas do [PRD v11.1.0](docs/11.1.0/prd/feature-telas-design.md) implementadas e executáveis localmente. A Fase 7 (nuvem) não foi implementada.

Telas e resultados dos testes: [evidências 11.1.0](docs/11.1.0/evidencias/README.md), [quality gates](docs/11.1.0/evidencias/quality-gates.md) e [evidências 11.0.0](docs/11.0.0/evidencias/README.md).

## Telas

| Tela | Caminho | Quem usa |
| --- | --- | --- |
| Entrar, pedir link, ativar convite | `/acesso`, `/recuperar`, `/ativar` | Todos |
| Início: painel do membro | `/` | Perfis sem painel administrativo |
| Início: painel administrativo | `/` | Admin, Secretaria |
| Aniversariantes | `/aniversariantes` | Admin, Secretaria |
| Meu perfil, editar, senha e sessões | `/perfil` | Todos |
| Membros: lista, ficha, cadastro, LGPD | `/membros` | Conforme o alcance do perfil |
| Comunicados: lista, detalhe, edição | `/comunicados` | Todos consultam; Admin e Secretaria gerenciam |
| Eventos: agenda, detalhe, inscrições, edição | `/eventos` | Todos consultam; Admin e Secretaria gerenciam |
| EBD: classes, chamada, pendências | `/ebd` | Admin, Secretaria, Professor |
| Escalas e ministérios | `/escalas` | Todos consultam |
| Células e reuniões | `/celulas` | Admin, Secretaria, Líder de célula |
| Financeiro | `/financeiro` | Admin, Tesouraria; balancete para a Secretaria |
| Importação | `/importacao` | Admin, Secretaria, Tesouraria |
| Usuários e permissões | `/usuarios` | Admin |
| Relatórios | `/relatorios` | Admin, Secretaria, Tesouraria |
| Histórico de atividades | `/auditoria` | Admin |
| Configurações: igreja, tema, sessão | `/configuracoes` | Todos; dados da igreja só o Admin altera |

## Stack

| Parte | Tecnologia |
| --- | --- |
| Backend | Rust em Cloudflare Worker (`core` puro e `worker` wasm32) |
| Frontend | Vue 3, TypeScript, Tailwind, `vue-i18n`, PWA |
| Banco | libSQL (`sqld` local; Turso em produção) |
| Anexos | URLs assinadas sobre o R2 simulado do `wrangler dev` |
| Testes | `cargo test`, `cargo llvm-cov`, Vitest, Playwright com `axe-core` |

## Como executar

Precisa somente de Docker. Nada de Rust ou Node é instalado no host.

```sh
cp .env.example .env              # ajuste as portas se estiverem ocupadas
docker compose up -d --build --wait
docker compose exec app node scripts/seed-demo.mjs   # dados fictícios
```

Abra <http://localhost:8787>. Para parar: `docker compose down`. Para apagar os dados: `docker compose down -v`.

### Portas

| Serviço | Padrão | Variável |
| --- | --- | --- |
| Aplicação (SPA e `/api`) | `127.0.0.1:8787` | `APP_HOST_PORT`, `APP_BIND` |
| `sqld` | `127.0.0.1:8080` | `SQLD_HOST_PORT`, `SQLD_BIND` |

As portas ficam somente em loopback, porque o modo de desenvolvimento entra sem senha. Não altere o bind em rede não confiável.

### Perfis de desenvolvimento

A tela inicial lista um usuário fictício por perfil. Não há senha. O seed cria todos.

| Perfil | Alcance principal |
| --- | --- |
| Administrador | Todos os módulos, usuários, auditoria e configurações |
| Secretaria | Membros, comunicados, eventos, EBD, células, escalas, balancete, relatórios, importação de membros |
| Tesouraria | Financeiro, ofertas da EBD, relatórios, importação de saldos |
| Professor da EBD | Chamada da própria turma |
| Líder de célula | Reuniões do próprio grupo |
| Líder de ministério | Escala do próprio ministério |
| Membro | Próprio perfil, comunicados, eventos, inscrições e escalas |

A API aceita os cabeçalhos `X-Dev-User-Id` e `X-Dev-Profile` somente no build `dev-auth` com `APP_ENV=dev`. Fora de `dev`, o build `dev-auth` responde 500.

## Testes

```sh
bash scripts/quality-gates.sh             # todos os gates; para no primeiro erro
bash scripts/quality-gates.sh --do-zero   # também apaga os caches de build
```

**Atenção:** o script apaga o banco e os anexos locais deste compose. Ao final, o banco fica com o seed de demonstração.

Para um gate isolado, use o service `tools` (no Git Bash, defina `MSYS_NO_PATHCONV=1`):

```sh
docker compose --profile tools run --rm -w /workspace/backend-rust tools cargo llvm-cov -p core --fail-under-lines 100
docker compose --profile tools run --rm -w /workspace/frontend-vue tools sh -c "npm ci && npm run test:unit -- --coverage"
docker compose --profile tools run --rm -w /workspace/e2e tools sh -c "npm ci && npx playwright test"
```

Sem `E2E_RESET=1`, o Playwright preserva o banco e cria registros de teste com sufixo numérico. Com `E2E_RESET=1`, cada teste recria o banco.

## Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `backend-rust/` | Workspace Rust e migrations |
| `frontend-vue/` | SPA; um diretório por módulo em `src/modules/` |
| `e2e/` | Playwright |
| `scripts/` | Entrypoint, seed, reset de teste e quality gates |
| `openspec/` | Especificações e decisões (`design.md`) |

## O que falta

Fase 7 (somente portas e feature flag `prod-cloud`):

- Auth0 (Google e Magic Link), validação de JWT e envio real de convite por SMTP. No ambiente local, o envio é simulado.
- Adapter R2 com URL assinada SigV4. O adapter atual responde indisponível. Ele também precisa de um `sha256` do objeto (o comprovante é conferido por hash) e de escrita única.
- Deploy em Cloudflare e Turso, backup (`turso db dump`, `age`, Google Drive) e `rclone` do R2.

Fluxos ainda não definidos (sugestões no [PRD v11.1.0](docs/11.1.0/prd/feature-telas-design.md)): visitante que vira membro, transferência, desligamento e falecimento, registro de batismo e entrada, cadastro individual de visitante na EBD.

Outros limites:

- Traduções `en` e `es`; multi-tenancy ativa.
- Itens do mockup marcados como "Futuro" (patrimônio, pastoral, diaconia, louvor, mídia, inventário) e pedidos de oração.
- Senha: os campos aparecem desabilitados; o acesso é por link ou Google.
- Fechamento mensal não tem reabertura.
- Testes de leitor de tela (NVDA, VoiceOver, TalkBack) não foram feitos. A verificação é automática, com `axe-core`.
- Uso real exige avaliação dos limites de CPU do plano gratuito da Cloudflare, não medidos localmente.

## Regras

Repositório público: nunca versione dado real de membro nem segredo. Instruções para agentes: [AGENTS.md](AGENTS.md).

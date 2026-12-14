#!/usr/bin/env bash
# Todos os quality gates (PRD §10.2 adaptado ao design), na ordem. Falha no primeiro erro.
# Precisa somente de Docker no host (Git Bash no Windows ou um shell no Linux).
#
#   bash scripts/quality-gates.sh             apaga os dados locais e mantém os caches de build
#   bash scripts/quality-gates.sh --do-zero   apaga também os caches (`docker compose down -v`)
#
# ATENÇÃO: os dados locais deste compose (banco e anexos) são apagados.
set -euo pipefail
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1

inicio=$SECONDS
gate() { printf '\n=== GATE %s ===\n' "$1"; }
# Toolchain no service `tools`: tools <diretório> <comando>
tools() {
    local dir=$1
    shift
    docker compose --profile tools run --rm -T -w "/workspace/$dir" -e E2E_RESET=1 tools sh -ec "$*"
}

gate "ambiente limpo"
if [ "${1:-}" = "--do-zero" ]; then
    docker compose --profile tools down -v --remove-orphans
else
    docker compose --profile tools down --remove-orphans
    projeto=$(docker compose config --format json | sed -n 's/^  "name": "\(.*\)",$/\1/p' | head -1)
    for volume in sqld_data local_storage; do
        docker volume rm -f "${projeto}_${volume}" >/dev/null
    done
fi

gate "compose up saudável"
docker compose up -d --build --wait
docker compose --profile tools build tools
docker compose ps

gate "digest do sqld"
docker image inspect ghcr.io/tursodatabase/libsql-server:latest --format '{{index .RepoDigests 0}}'

gate "cargo fmt"
tools backend-rust 'cargo fmt --all --check'

gate "cargo clippy nativo"
tools backend-rust 'cargo clippy --workspace --all-targets -- -D warnings'

gate "cargo clippy wasm32 (dev-auth, prod-cloud e sem features)"
tools backend-rust '
    cargo clippy -p genova-worker --target wasm32-unknown-unknown -- -D warnings
    cargo clippy -p genova-worker --target wasm32-unknown-unknown --features dev-auth -- -D warnings
    cargo clippy -p genova-worker --target wasm32-unknown-unknown --features prod-cloud -- -D warnings'

gate "cargo llvm-cov core (100% das linhas)"
tools backend-rust 'cargo llvm-cov -p core --fail-under-lines 100'

gate "integração do worker contra sqld"
tools backend-rust "cargo test -p genova-worker --test '*'"

gate "frontend: dependências e npm audit"
tools frontend-vue 'npm ci --no-fund && npm audit'

gate "frontend: type-check"
tools frontend-vue 'npm run type-check'

gate "frontend: lint"
tools frontend-vue 'npm run lint'

gate "frontend: vitest (100%)"
tools frontend-vue 'npm run test:unit -- --coverage'

gate "seed-demo"
docker compose exec -T app node scripts/seed-demo.mjs

gate "playwright (desktop e mobile, com axe)"
# Imagens antigas saem antes: a pasta mostra somente o que esta execução gerou.
rm -f docs/11.0.0/evidencias/*.png docs/11.1.0/evidencias/*.png
tools e2e 'npm ci --no-fund && npm audit && npx playwright test'

gate "dados finais de demonstração"
tools e2e 'node ../scripts/reset-db.mjs'

printf '\nTODOS OS GATES PASSARAM em %ss\n' "$((SECONDS - inicio))"

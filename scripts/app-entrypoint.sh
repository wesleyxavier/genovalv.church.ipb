#!/bin/sh
# Migra o banco e sobe o `wrangler dev` servindo a SPA e o Worker na mesma origem.
set -eu

cd /app/backend-rust
node scripts/migrate.mjs

if [ "${SEED_DEMO:-false}" = "true" ]; then
    node /app/scripts/seed-demo.mjs
fi

# Segredo das URLs assinadas: gerado uma vez e mantido no volume (design D26).
storage_dir="${LOCAL_STORAGE_DIR:-/data/storage}"
if [ -z "${STORAGE_SIGNING_SECRET:-}" ]; then
    secret_file="$storage_dir/.signing-secret"
    if [ ! -s "$secret_file" ]; then
        (umask 077 && node -e "process.stdout.write(require('crypto').randomBytes(32).toString('hex'))" >"$secret_file")
    fi
    STORAGE_SIGNING_SECRET="$(cat "$secret_file")"
fi

exec node_modules/.bin/wrangler dev \
    --ip 0.0.0.0 --port 8787 \
    --persist-to "$storage_dir" \
    --test-scheduled \
    --show-interactive-dev-session=false \
    --var "APP_ENV:${APP_ENV:-dev}" \
    --var "TURSO_URL:${TURSO_URL:-http://sqld:8080}" \
    --var "TURSO_AUTH_TOKEN:${TURSO_AUTH_TOKEN:-local-dev-token}" \
    --var "DEV_AUTH_PROFILE:${DEV_AUTH_PROFILE:-}" \
    --var "DEV_AUTH_USER_ID:${DEV_AUTH_USER_ID:-}" \
    --var "STORAGE_SIGNING_SECRET:$STORAGE_SIGNING_SECRET"

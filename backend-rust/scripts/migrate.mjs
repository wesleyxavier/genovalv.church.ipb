// Aplica as migrations pendentes, cada uma em sua própria transação.
import { readdir, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { column, pipeline, waitForHealth } from './hrana.mjs'

const dir = process.env.MIGRATIONS_DIR ?? fileURLToPath(new URL('../migrations', import.meta.url))

async function main() {
  await waitForHealth()
  const table = await column("SELECT name FROM sqlite_master WHERE type = 'table' AND name = '_schema_migrations'")
  const applied = new Set(table.length ? await column('SELECT version FROM _schema_migrations') : [])

  const files = (await readdir(dir)).filter((f) => /^\d{4}_[a-z0-9_]+\.sql$/.test(f)).sort()
  let count = 0
  for (const file of files) {
    const version = file.replace(/\.sql$/, '')
    if (applied.has(version)) continue
    const sql = await readFile(join(dir, file), 'utf8')
    const now = new Date().toISOString().replace(/\.\d{3}Z$/, 'Z')
    // `sequence` evita separar statements (triggers contêm `;`). Em erro, o stream
    // fecha sem COMMIT e o banco desfaz tudo.
    const script = `BEGIN;\n${sql}\n;INSERT INTO _schema_migrations (version, applied_at) VALUES ('${version}', '${now}');\nCOMMIT;`
    try {
      await pipeline([{ type: 'sequence', sql: script }])
    } catch (error) {
      throw new Error(`${version}: ${error.message}`)
    }
    count += 1
    console.log(`migration aplicada: ${version}`)
  }
  console.log(`migrations pendentes aplicadas: ${count}`)
}

main().catch((error) => {
  console.error(`falha na migration: ${error.message}`)
  process.exitCode = 1
})

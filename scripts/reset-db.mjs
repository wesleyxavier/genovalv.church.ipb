// Apaga o banco de DESENVOLVIMENTO, reaplica as migrations e o seed. Usado pelo E2E quando
// `E2E_RESET=1`, para os testes e as capturas partirem sempre dos mesmos dados fictícios.
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { execute, pipeline, waitForHealth } from '../backend-rust/scripts/hrana.mjs'

const url = process.env.TURSO_URL ?? 'http://sqld:8080'
if (process.env.E2E_RESET !== '1' || !/^http:\/\/(sqld|localhost|127\.0\.0\.1)(:\d+)?\/?$/.test(url)) {
  console.error('reset-db: recusado. Exige E2E_RESET=1 e o banco local.')
  process.exit(1)
}

await waitForHealth()
const [objetos] = await pipeline([
  execute(
    `SELECT type, name FROM sqlite_master WHERE type IN ('trigger', 'table')
     AND name NOT LIKE 'sqlite~_%' ESCAPE '~' AND name NOT LIKE 'libsql~_%' ESCAPE '~'`,
  ),
])
const linhas = objetos.rows.map(([tipo, nome]) => ({ tipo: tipo.value, nome: nome.value }))
// Gatilhos primeiro. As chaves estrangeiras ficam desligadas somente neste stream.
linhas.sort((a, b) => Number(a.tipo === 'table') - Number(b.tipo === 'table'))
await pipeline([
  execute('PRAGMA foreign_keys = OFF'),
  ...linhas.map(({ tipo, nome }) => execute(`DROP ${tipo === 'table' ? 'TABLE' : 'TRIGGER'} IF EXISTS "${nome}"`)),
])

const rodar = (arquivo) =>
  execFileSync('node', [fileURLToPath(new URL(arquivo, import.meta.url))], {
    env: { ...process.env, TURSO_URL: url },
    stdio: ['ignore', 'ignore', 'inherit'],
  })
rodar('../backend-rust/scripts/migrate.mjs')
rodar('./seed-demo.mjs')

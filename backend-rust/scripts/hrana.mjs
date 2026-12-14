// Cliente Hrana mínimo (Node, zero dependências) para os scripts de banco.
const base = (process.env.TURSO_URL ?? 'http://sqld:8080')
  .replace(/^libsql:\/\//, 'https://')
  .replace(/\/+$/, '')
const token = process.env.TURSO_AUTH_TOKEN ?? ''

export async function waitForHealth(timeoutMs = 60_000) {
  const deadline = Date.now() + timeoutMs
  for (;;) {
    const ok = await fetch(`${base}/health`).then((r) => r.ok, () => false)
    if (ok) return
    if (Date.now() > deadline) throw new Error('banco indisponivel')
    await new Promise((resolve) => setTimeout(resolve, 500))
  }
}

/** Envia os requests em um único stream, que é fechado ao final. */
export async function pipeline(requests) {
  const headers = { 'content-type': 'application/json' }
  if (token) headers.authorization = `Bearer ${token}`
  const response = await fetch(`${base}/v2/pipeline`, {
    method: 'POST',
    headers,
    body: JSON.stringify({ baton: null, requests: [...requests, { type: 'close' }] }),
  })
  if (!response.ok) throw new Error(`banco respondeu ${response.status}`)
  const { results } = await response.json()
  const failed = results.find((r) => r.type === 'error')
  if (failed) throw new Error(failed.error.message)
  return results.map((r) => r.response.result)
}

const arg = (v) => {
  if (v === null) return { type: 'null' }
  if (typeof v === 'number') return { type: 'integer', value: String(v) }
  return { type: 'text', value: v }
}

export const execute = (sql, args = []) => ({ type: 'execute', stmt: { sql, args: args.map(arg) } })

/** Executa um SELECT e devolve a primeira coluna de cada linha. */
export async function column(sql) {
  const [result] = await pipeline([execute(sql)])
  return result.rows.map((row) => row[0].value)
}

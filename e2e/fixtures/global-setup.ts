import { execFileSync } from 'node:child_process'
import { resolve } from 'node:path'

/** Garante um usuário fictício por perfil (idempotente). */
export default function globalSetup() {
  execFileSync('node', [resolve(__dirname, '../../scripts/seed-demo.mjs')], {
    env: { ...process.env, TURSO_URL: process.env.TURSO_URL ?? 'http://sqld:8080' },
    stdio: 'inherit',
  })
}

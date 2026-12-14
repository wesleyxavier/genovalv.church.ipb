// Dados fictícios idempotentes para desenvolvimento e E2E (design D34):
// um usuário por perfil. O Admin já vem da migration 0002.
// Uso: docker compose exec app node scripts/seed-demo.mjs
import { execute, pipeline, waitForHealth } from '../backend-rust/scripts/hrana.mjs'

const CHURCH_ID = '01930000-0000-7000-8000-000000000001'
const AT = '2026-12-14T00:00:00Z'
const PERFIS = ['Secretaria', 'Tesouraria', 'ProfessorEBD', 'LiderCelula', 'LiderMinisterio', 'Membro']

/** CPF sintético de prefixo 000 com dígitos verificadores válidos. */
function cpfFicticio(n) {
  const digits = `000${String(n).padStart(6, '0')}`.split('').map(Number)
  for (const size of [9, 10]) {
    const sum = digits.slice(0, size).reduce((acc, d, i) => acc + d * (size + 1 - i), 0)
    digits.push(((sum * 10) % 11) % 10)
  }
  return digits.join('')
}

export const usuarios = PERFIS.map((perfil, i) => {
  const n = i + 2
  return {
    id: `01930000-0000-7000-8000-0000000001${String(n).padStart(2, '0')}`,
    perfil,
    nome: `Pessoa Exemplo ${n}`,
    exibicao: `Exemplo ${n}`,
    email: `pessoa${n}@example.com`,
    telefone: `000000000${String(n).padStart(2, '0')}`,
    cpf: cpfFicticio(n),
  }
})

await waitForHealth()
await pipeline(
  usuarios.map((u) =>
    execute(
      `INSERT OR IGNORE INTO membros (id, church_id, nome_completo, nome_exibicao, cpf, telefone, email, perfil,
         consentimento_lgpd_versao, consentimento_lgpd_em, created_at, updated_at)
       VALUES (?, ?, ?, ?, ?, ?, ?, ?, '1.0', ?, ?, ?)`,
      [u.id, CHURCH_ID, u.nome, u.exibicao, u.cpf, u.telefone, u.email, u.perfil, AT, AT, AT],
    ),
  ),
)
console.log(`seed-demo: ${usuarios.length} usuarios ficticios garantidos`)

// Dados fictícios idempotentes para desenvolvimento e E2E (design D34):
// um usuário por perfil e membros para a lista (paginação, vínculos e situações).
// O Admin já vem da migration 0002.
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

// Membros sem acesso especial; `n` define nome, contato e CPF sintéticos.
export const membros = Array.from({ length: 24 }, (_, i) => {
  const n = i + 10
  const inativo = n % 11 === 0
  return {
    id: `01930000-0000-7000-8000-0000000002${n}`,
    nome: `Pessoa Exemplo ${n}`,
    exibicao: `Exemplo ${n}`,
    email: `pessoa${n}@example.com`,
    telefone: `000000000${n}`,
    cpf: cpfFicticio(n),
    vinculo: ['MEMBRO', 'MEMBRO', 'CONGREGADO', 'MEMBRO', 'VISITANTE'][i % 5],
    ativo: inativo ? 0 : 1,
    retencao: inativo ? '2028-12-13T00:00:00Z' : null,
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
await pipeline(
  membros.map((m) =>
    execute(
      `INSERT OR IGNORE INTO membros (id, church_id, nome_completo, nome_exibicao, cpf, telefone, email, perfil,
         vinculo, ativo, retencao_ate, consentimento_lgpd_versao, consentimento_lgpd_em, created_at, updated_at)
       VALUES (?, ?, ?, ?, ?, ?, ?, 'Membro', ?, ?, ?, '1.0', ?, ?, ?)`,
      [m.id, CHURCH_ID, m.nome, m.exibicao, m.cpf, m.telefone, m.email, m.vinculo, m.ativo, m.retencao, AT, AT, AT],
    ),
  ),
)
// Classes fictícias da EBD. A primeira é do usuário Professor da EBD.
const membro = (n) => `01930000-0000-7000-8000-0000000002${n}`
const faixa = (de, ate) => Array.from({ length: ate - de + 1 }, (_, i) => de + i).filter((n) => n % 11 !== 0)
export const classes = [
  { n: 1, nome: 'Adultos', faixa: '18 a 60 anos', professor: usuarios[2].id, alunos: faixa(10, 17) },
  { n: 2, nome: 'Jovens', faixa: '13 a 17 anos', professor: usuarios[0].id, alunos: faixa(18, 23) },
  { n: 3, nome: 'Crianças', faixa: '6 a 12 anos', professor: membro(24), alunos: faixa(25, 29) },
].map((c) => ({ ...c, id: `01930000-0000-7000-8000-00000000030${c.n}` }))

await pipeline(
  classes.map((c) =>
    execute(
      `INSERT OR IGNORE INTO ebd_classes (id, church_id, nome, faixa_etaria, professor_id, created_at, updated_at)
       VALUES (?, ?, ?, ?, ?, ?, ?)`,
      [c.id, CHURCH_ID, c.nome, c.faixa, c.professor, AT, AT],
    ),
  ),
)
await pipeline(
  classes.flatMap((c) =>
    c.alunos.map((n) =>
      execute(
        `INSERT OR IGNORE INTO ebd_matriculas (classe_id, membro_id, church_id, created_at) VALUES (?, ?, ?, ?)`,
        [c.id, membro(n), CHURCH_ID, AT],
      ),
    ),
  ),
)
console.log(
  `seed-demo: ${usuarios.length} usuarios, ${membros.length} membros e ${classes.length} classes ficticios garantidos`,
)

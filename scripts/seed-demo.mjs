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
// Escalas e células (datas relativas ao dia do primeiro seed).
const hoje = new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' }).format(new Date())
const somarDias = (data, dias) => new Date(Date.parse(`${data}T12:00:00Z`) + dias * 86_400_000).toISOString().slice(0, 10)
const diaDaSemana = new Date(`${hoje}T12:00:00Z`).getUTCDay()
const domingo = somarDias(hoje, 7 - diaDaSemana)
const id = (grupo, n) => `01930000-0000-7000-8000-000000000${grupo}${String(n).padStart(2, '0')}`
const inserir = (tabela, linhas) =>
  pipeline(
    linhas.map((linha) =>
      execute(
        `INSERT OR IGNORE INTO ${tabela} (${Object.keys(linha).join(', ')})
         VALUES (${Object.keys(linha).map(() => '?').join(', ')})`,
        Object.values(linha),
      ),
    ),
  )
const [lider, liderMinisterio] = [usuarios[3].id, usuarios[4].id]
const carimbo = { created_at: AT, updated_at: AT }

// Famílias e datas de nascimento fictícias. A primeira é a do usuário Membro.
export const familias = [
  { n: 1, nome: 'Família Exemplo Um', pessoas: [[usuarios[5].id, '1985-01-12'], [membro(10), '1987-12-18'], [membro(14), '2014-12-30']] },
  { n: 2, nome: 'Família Exemplo Dois', pessoas: [[membro(12), '1979-03-02'], [membro(13), '1981-07-25']] },
].map((f) => ({ ...f, id: id('c', f.n) }))
await inserir(
  'familias',
  familias.map((f) => ({ id: f.id, church_id: CHURCH_ID, nome: f.nome })),
)
await inserir(
  'membros_extra',
  familias.flatMap((f) =>
    f.pessoas.map(([pessoa, data]) => ({ membro_id: pessoa, church_id: CHURCH_ID, data_nascimento: data, familia_id: f.id })),
  ),
)

// Comunicados e eventos fictícios, com datas relativas ao dia do seed.
const [secretaria, membroDemo] = [usuarios[0].id, usuarios[5].id]
export const comunicados = [
  { n: 1, titulo: 'Culto de Natal', conteudo: 'Venha celebrar conosco o nascimento de Jesus!', dias: -4, estado: 'PUBLICADO' },
  { n: 2, titulo: 'Horário de Culto', conteudo: 'Os cultos de domingo começam às 9h e às 19h.', dias: -9, estado: 'PUBLICADO' },
  { n: 3, titulo: 'Campanha de Natal', conteudo: 'Traga um alimento não perecível para a campanha.', dias: -13, estado: 'PUBLICADO' },
  { n: 4, titulo: 'Novas turmas da EBD', conteudo: 'Rascunho de exemplo sobre as turmas do próximo ano.', dias: null, estado: 'RASCUNHO' },
].map((c) => ({ ...c, id: id('d', c.n) }))
await inserir(
  'comunicados',
  comunicados.map((c) => ({
    id: c.id, church_id: CHURCH_ID, titulo: c.titulo, conteudo: c.conteudo, estado: c.estado,
    publica_em: c.dias === null ? null : somarDias(hoje, c.dias), autor_id: secretaria, ...carimbo,
  })),
)
export const eventos = [
  { n: 1, titulo: 'Conferência de Jovens', descricao: 'Um encontro especial para nossa juventude.', dias: 6, inicio: '19:30', fim: '21:30', estado: 'PUBLICADO' },
  { n: 2, titulo: 'Culto de Oração', descricao: 'Momento de oração e comunhão com a igreja.', dias: 3, inicio: '19:30', fim: '20:30', estado: 'PUBLICADO' },
  { n: 3, titulo: 'Ensaio do Coral', descricao: null, dias: 2, inicio: '20:00', fim: '21:00', estado: 'CANCELADO' },
  { n: 4, titulo: 'Reunião de Planejamento', descricao: null, dias: 9, inicio: '09:00', fim: '11:00', estado: 'RASCUNHO' },
  { n: 5, titulo: 'Mutirão de Limpeza', descricao: null, dias: -7, inicio: '08:00', fim: '12:00', estado: 'PUBLICADO' },
].map((e) => ({ ...e, id: id('e', e.n) }))
await inserir(
  'eventos',
  eventos.map((e) => ({
    id: e.id, church_id: CHURCH_ID, titulo: e.titulo, descricao: e.descricao,
    inicio: `${somarDias(hoje, e.dias)}T${e.inicio}`, fim: `${somarDias(hoje, e.dias)}T${e.fim}`,
    local: 'Templo Principal', responsavel: 'Equipe Exemplo', estado: e.estado, ...carimbo,
  })),
)
await inserir('inscricoes', [{ evento_id: id('e', 1), membro_id: membroDemo, church_id: CHURCH_ID, created_at: AT }])

export const cultos = [
  { n: 1, titulo: 'Culto de Domingo - Manhã', data: domingo, inicio: '09:00', fim: '11:00' },
  { n: 2, titulo: 'Culto de Domingo - Noite', data: domingo, inicio: '19:00', fim: '20:30' },
  { n: 3, titulo: 'Culto de Domingo - Noite', data: somarDias(domingo, 7), inicio: '19:00', fim: '20:30' },
  { n: 4, titulo: 'Culto de Domingo - Noite', data: somarDias(domingo, -7), inicio: '19:00', fim: '20:30' },
].map((c) => ({ ...c, id: id('4', c.n) }))
await inserir(
  'cultos',
  cultos.map((c) => ({
    id: c.id, church_id: CHURCH_ID, titulo: c.titulo, data_culto: c.data,
    horario_inicio: c.inicio, horario_fim: c.fim, created_at: AT,
  })),
)
const itens = [
  [1, 'Louvor', 'Voz', membro(10), 1],
  [1, 'Louvor', 'Teclado', membro(12), 0],
  [1, 'Recepção', 'Porta principal', membro(14), 1],
  [1, 'Som e Mídia', 'Mesa de som', membro(16), 0],
  [2, 'Louvor', 'Voz', membro(13), 0],
  [2, 'Recepção', 'Porta principal', membro(15), 0],
  [3, 'Louvor', 'Violão', membro(12), 0],
  [4, 'Louvor', 'Voz', membro(10), 1],
]
await inserir(
  'escalas_itens',
  itens.map(([culto, ministerio, funcao, pessoa, confirmado], i) => ({
    id: id('5', i + 1), church_id: CHURCH_ID, culto_id: id('4', culto),
    ministerio, funcao, membro_id: pessoa, confirmado, ...carimbo,
  })),
)
const vinculos = (tabela, pares) =>
  inserir(
    tabela,
    pares.map(([ministerio, pessoa]) => ({ church_id: CHURCH_ID, ministerio, membro_id: pessoa, created_at: AT })),
  )
await vinculos('ministerio_lideres', [['Louvor', liderMinisterio], ['Recepção', usuarios[0].id]])
await vinculos('ministerio_membros', [
  ...[10, 12, 13].map((n) => ['Louvor', membro(n)]),
  ...[14, 15].map((n) => ['Recepção', membro(n)]),
  ['Som e Mídia', membro(16)],
])

export const celulas = [
  { n: 1, nome: 'Grupo Vida', lider, anfitriao: 'Casa Exemplo do Centro', dia: 3, horario: '20:00', alunos: faixa(10, 17) },
  { n: 2, nome: 'Grupo Esperança', lider: membro(24), anfitriao: 'Salão Exemplo', dia: 4, horario: '19:30', alunos: faixa(18, 23) },
].map((c) => ({ ...c, id: id('6', c.n) }))
await inserir(
  'celulas',
  celulas.map((c) => ({
    id: c.id, church_id: CHURCH_ID, nome: c.nome, lider_id: c.lider,
    anfitriao_nome: c.anfitriao, dia_semana: c.dia, horario: c.horario, ...carimbo,
  })),
)
await inserir(
  'celula_membros',
  celulas.flatMap((c) =>
    c.alunos.map((n) => ({ celula_id: c.id, membro_id: membro(n), church_id: CHURCH_ID, created_at: AT })),
  ),
)
// Duas quartas-feiras anteriores do Grupo Vida.
const quarta = somarDias(hoje, -(((diaDaSemana - 3 + 7) % 7) || 7))
await inserir(
  'celula_reunioes',
  [
    { n: 1, data: somarDias(quarta, -7), presentes: 7, visitantes: 0, oferta: 4500, pedidos: null },
    { n: 2, data: somarDias(quarta, -14), presentes: 6, visitantes: 2, oferta: 3850, pedidos: 'Pelas famílias do grupo.' },
  ].map((r) => ({
    id: id('7', r.n), church_id: CHURCH_ID, celula_id: id('6', 1), data_reuniao: r.data,
    presentes_qtd: r.presentes, visitantes_qtd: r.visitantes, oferta_centavos: r.oferta,
    pedidos_oracao: r.pedidos, registrado_por: lider, created_at: AT,
  })),
)
// Financeiro: compromissos, lançamentos do mês e uma oferta da EBD a confirmar.
const fundo = (n) => `01930000-0000-7000-8000-00000000000${n}`
const [FUNDO_GERAL, FUNDO_MISSOES, FUNDO_CONSTRUCAO] = [fundo(3), fundo(4), fundo(5)]
const tesoureiro = usuarios[1].id
await inserir(
  'compromissos_missionarios',
  [
    { n: 1, nome: 'Missionário Exemplo Norte', campo: 'Campo Exemplo do Norte', valor: 180000 },
    { n: 2, nome: 'Projeto Exemplo Sertão', campo: 'Campo Exemplo do Sertão', valor: 120000 },
  ].map((c) => ({
    id: id('8', c.n), church_id: CHURCH_ID, missionario_nome: c.nome, campo_missionario: c.campo,
    valor_mensal_centavos: c.valor, created_at: AT,
  })),
)
const lancamentos = [
  [1, FUNDO_GERAL, 'ENTRADA', 'Dízimo', 'Dízimos do culto da manhã', 425000],
  [2, FUNDO_GERAL, 'ENTRADA', 'Oferta', 'Ofertas do culto da noite', 98050],
  [3, FUNDO_MISSOES, 'ENTRADA', 'Oferta missionária', 'Campanha de missões', 160000],
  [4, FUNDO_CONSTRUCAO, 'ENTRADA', 'Campanha', 'Campanha de construção', 75000],
  [5, FUNDO_GERAL, 'SAIDA', 'Água e energia', 'Conta de energia do templo', 64230],
  [6, FUNDO_GERAL, 'SAIDA', 'Material', 'Material da escola dominical', 21890],
]
// O trigger de mês fechado dispara mesmo com OR IGNORE: só insere o que ainda não existe.
await pipeline(
  lancamentos.map(([n, fundoId, tipo, categoria, descricao, valor]) =>
    execute(
      `INSERT INTO lancamentos_financeiros (id, church_id, fundo_id, competencia, tipo, categoria, valor_centavos,
         descricao, criado_por, created_at)
       SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM lancamentos_financeiros WHERE id = ?)`,
      [id('9', n), CHURCH_ID, fundoId, hoje.slice(0, 7), tipo, categoria, valor, descricao, tesoureiro,
        `${hoje}T12:0${n}:00Z`, id('9', n)],
    ),
  ),
)
const aula = somarDias(domingo, -14)
await inserir('ebd_chamadas', [
  {
    id: id('a', 1), church_id: CHURCH_ID, classe_id: classes[0].id, data_aula: aula,
    oferta_centavos: 8750, registrado_por: usuarios[2].id, ...carimbo,
  },
])
// Presenças da aula, para o histórico da turma não mostrar oferta sem ninguém presente.
await pipeline(
  classes[0].alunos.map((n, i) =>
    execute(
      `INSERT OR IGNORE INTO ebd_presencas (chamada_id, membro_id, presente, updated_at)
       SELECT id, ?, ?, ? FROM ebd_chamadas WHERE id = ?`,
      [membro(n), i === 2 ? 0 : 1, AT, id('a', 1)],
    ),
  ),
)
// A chamada pode já existir com outro id (mesma classe e data): a oferta segue o que ficou gravado.
await pipeline([
  execute(
    `INSERT OR IGNORE INTO ofertas_ebd_pendentes (id, church_id, chamada_id, valor_centavos, status, created_at)
     SELECT ?, church_id, id, oferta_centavos, 'PENDENTE', ? FROM ebd_chamadas
     WHERE id = ? AND oferta_centavos > 0`,
    [id('b', 1), AT, id('a', 1)],
  ),
])
// Administração: dados da igreja, aniversariantes do mês, um convite sem uso e o histórico.
await inserir('configuracoes', [{ church_id: CHURCH_ID, nome: 'Igreja Exemplo', endereco: 'Rua Exemplo, 123' }])
const mesAtual = hoje.slice(5, 7)
await inserir(
  'membros_extra',
  [[15, '1994-06'], [16, '1981-12'], [17, '2008-18'], [18, '1975-25']].map(([n, anoDia]) => {
    const [ano, dia] = anoDia.split('-')
    return { membro_id: membro(n), church_id: CHURCH_ID, data_nascimento: `${ano}-${mesAtual}-${dia}` }
  }),
)
await inserir('convites_acesso', [
  {
    token_hash: '0'.repeat(64), church_id: CHURCH_ID, membro_id: membro(19), email_destino: 'pessoa19@example.com',
    expires_at: `${somarDias(hoje, 7)}T12:00:00Z`, created_at: `${somarDias(hoje, -1)}T12:00:00Z`,
  },
])
const admin = '01930000-0000-7000-8000-000000000002'
await inserir(
  'auditoria_acoes',
  [
    [1, secretaria, 'comunicado.publicar', 'comunicado', id('d', 1), -4],
    [2, admin, 'usuario.permissao', 'membro', secretaria, -3],
    [3, secretaria, 'evento.publicar', 'evento', id('e', 1), -2],
  ].map(([n, ator, acao, entidade, alvo, dias]) => ({
    id: id('f', n), church_id: CHURCH_ID, actor_user_id: ator, acao, entidade, entidade_id: alvo,
    created_at: `${somarDias(hoje, dias)}T12:00:00Z`,
  })),
)

console.log(
  `seed-demo: ${usuarios.length} usuarios, ${membros.length} membros, ${classes.length} classes, ` +
    `${comunicados.length} comunicados, ${eventos.length} eventos, ${cultos.length} cultos e ${celulas.length} celulas ficticios garantidos`,
)

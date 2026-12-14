// @vitest-environment node
/** EBD: regras da chamada, fluxo offline sobre a Outbox e o cache reais, e ViewModels. */
import { IDBFactory } from 'fake-indexeddb'
import { beforeEach, describe, expect, it, vi, type Mock } from 'vitest'
import { createDbProvider } from '@/infrastructure/offline/indexeddb'
import { EncryptedCache, importKey } from '@/infrastructure/offline/indexeddb_cipher'
import { OutboxQueue } from '@/infrastructure/offline/outbox_queue'
import { uuidv7 } from '@/shared/helpers/uuid'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession, type Perfil } from '@/shared/session/session'
import { tr } from '@/testing/fakes'
import {
  type Aluno,
  type Chamada,
  type Classe,
  createEbdRepository,
  type EbdRepository,
  type Pacote,
  type Pessoa,
} from './repository/ebd.repository'
import {
  caminhoChamada,
  centavosParaTexto,
  chamadaVazia,
  contarPresentes,
  dataDeHoje,
  definirValor,
  EPOCA,
  lerCaminho,
  marcarPresenca,
  mesclar,
  montarEnvio,
  paraCentavos,
  proximoInstante,
} from './use-cases/chamada'
import { candidatos, formularioVazio, paraDados, separarProfessores, validarClasse } from './use-cases/classes'
import {
  aplicarResposta,
  carregarChamada,
  carregarTurmas,
  type EbdDeps,
  listarPendencias,
  prepararPacote,
  salvarChamada,
  TIPO_CHAMADA,
} from './use-cases/offline'
import { useChamadaViewModel } from './viewmodels/useChamada.viewmodel'
import { useClasseViewModel } from './viewmodels/useClasse.viewmodel'
import { useClasseFormViewModel } from './viewmodels/useClasseForm.viewmodel'
import { useClassesViewModel } from './viewmodels/useClasses.viewmodel'
import { useFolhaViewModel } from './viewmodels/useFolha.viewmodel'
import { usePendenciasViewModel } from './viewmodels/usePendencias.viewmodel'

const AGORA = new Date('2026-12-14T12:00:00.000Z')
const HOJE = '2026-12-14'
const T1 = '2026-12-14T10:00:00.000Z'

const classe: Classe = {
  id: 'c1',
  nome: 'Adultos',
  faixa_etaria: '18+',
  professor_id: 'u1',
  professor_nome: 'Exemplo 4',
  ativa: true,
  total_alunos: 2,
}
const alunos: Aluno[] = [
  { membro_id: 'a1', nome: 'Pessoa Exemplo 10' },
  { membro_id: 'a2', nome: 'Pessoa Exemplo 11' },
]
const pessoas: Pessoa[] = [
  { id: 'a1', nome_completo: 'Pessoa Exemplo 10', perfil: 'Membro' },
  { id: 'p1', nome_completo: 'Professora Exemplo', perfil: 'ProfessorEBD' },
  { id: 'p2', nome_completo: 'Pessoa Nova', perfil: 'Membro' },
]

function registrada(parcial: Partial<Chamada> = {}): Chamada {
  return { ...chamadaVazia('c1', HOJE), registrada: true, ...parcial }
}
const pacote = (chamadas: Chamada[] = []): Pacote => ({
  gerado_em: T1,
  hoje: HOJE,
  classes: [{ ...classe, alunos }],
  chamadas,
})

function fakeRepo() {
  return {
    listarClasses: vi.fn(async () => [classe, { ...classe, id: 'c2', ativa: false }]),
    obterClasse: vi.fn(async () => ({ ...classe, alunos })),
    criarClasse: vi.fn(async () => ({ id: 'nova' })),
    atualizarClasse: vi.fn(async () => undefined),
    matricular: vi.fn(async () => undefined),
    desmatricular: vi.fn(async () => undefined),
    historico: vi.fn(async () => []),
    obterChamada: vi.fn(async () => ({ ...chamadaVazia('c1', HOJE), classe, alunos })),
    pacote: vi.fn(async () => pacote()),
    pessoas: vi.fn(async () => pessoas),
  } satisfies EbdRepository
}

interface Ambiente {
  deps: EbdDeps
  repo: ReturnType<typeof fakeRepo>
  outbox: OutboxQueue
  cache: EncryptedCache
  sender: Mock<() => Promise<unknown>>
  rede: { online: boolean }
}

let env: Ambiente

beforeEach(async () => {
  const factory = new IDBFactory()
  const db = createDbProvider(() => factory)
  const key = await importKey(btoa('k'.repeat(32)))
  let sequencia = 0
  const outbox = new OutboxQueue({ db, key: () => key, userId: () => 'u1', newId: () => uuidv7(++sequencia) })
  const cache = new EncryptedCache(db, () => key)
  const repo = fakeRepo()
  const rede = { online: true }
  const sender = vi.fn(async (): Promise<unknown> => {
    if (!rede.online) throw new ApiError('ERR_OFFLINE', 0)
    return { chamada: registrada(), warnings: [] }
  })
  const deps: EbdDeps = {
    repo,
    cache,
    outbox,
    sender,
    userId: () => 'u1',
    online: () => rede.online,
    agora: () => AGORA,
  }
  env = { deps, repo, outbox, cache, sender, rede }
})

const offline = () => new ApiError('ERR_OFFLINE', 0)
const recusa = () => new ApiError('ERR_ALUNO_NAO_MATRICULADO', 422)
/** Espera o IndexedDB em memória e as cadeias disparadas por `onChange`. */
const assentar = () => new Promise((resolve) => setTimeout(resolve, 30))

describe('repository', () => {
  it('usa os endpoints da EBD e pagina os membros', async () => {
    const chamadas: [string, string][] = []
    const paginas = [
      { items: [pessoas[0]], total: 2 },
      { items: [pessoas[1]], total: 2 },
    ]
    const fetch = vi.fn(async (url: RequestInfo | URL, init?: RequestInit) => {
      chamadas.push([init!.method!, String(url)])
      const corpo = String(url).includes('/membros') ? paginas.shift() : { items: [], id: 'x' }
      return new Response(JSON.stringify(corpo))
    })
    const repo = createEbdRepository(createApiClient({ fetch, devUserId: () => null }))
    const dados = paraDados({ ...formularioVazio(), nome: 'Adultos', professor_id: 'p1' })
    await repo.listarClasses()
    await repo.obterClasse('c 1')
    await repo.criarClasse(dados)
    await repo.atualizarClasse('c1', dados)
    await repo.matricular('c1', 'a1')
    await repo.desmatricular('c1', 'a1')
    await repo.historico('c1')
    await repo.obterChamada('c1', HOJE)
    await repo.pacote()
    expect(await repo.pessoas()).toHaveLength(2)
    expect(chamadas.map((c) => c.join(' '))).toEqual([
      'GET /api/ebd/classes',
      'GET /api/ebd/classes/c%201',
      'POST /api/ebd/classes',
      'PUT /api/ebd/classes/c1',
      'PUT /api/ebd/classes/c1/matriculas/a1',
      'DELETE /api/ebd/classes/c1/matriculas/a1',
      'GET /api/ebd/classes/c1/chamadas?page_size=8',
      `GET /api/ebd/classes/c1/chamadas/${HOJE}`,
      'GET /api/ebd/offline-pacote',
      'GET /api/membros?situacao=ativos&page=1&page_size=100',
      'GET /api/membros?situacao=ativos&page=2&page_size=100',
    ])
    paginas.push({ items: [], total: 5 })
    expect(await repo.pessoas()).toEqual([])
  })
})

describe('regras da chamada', () => {
  it('mescla por campo e por presença, mantendo a base no empate', () => {
    const base = registrada({
      visitantes_qtd: { valor: 1, updated_at: T1 },
      biblias_qtd: { valor: 2, updated_at: T1 },
      oferta_centavos: { valor: 100, updated_at: T1 },
      presencas: [
        { membro_id: 'a1', presente: true, updated_at: T1 },
        { membro_id: 'a3', presente: true, updated_at: T1 },
      ],
    })
    const local = registrada({
      visitantes_qtd: { valor: 9, updated_at: T1 },
      biblias_qtd: { valor: 5, updated_at: AGORA.toISOString() },
      oferta_centavos: { valor: 200, updated_at: AGORA.toISOString() },
      presencas: [
        { membro_id: 'a1', presente: false, updated_at: AGORA.toISOString() },
        { membro_id: 'a2', presente: true, updated_at: T1 },
        { membro_id: 'a3', presente: false, updated_at: EPOCA },
      ],
    })
    const junta = mesclar(base, local)
    expect([junta.visitantes_qtd.valor, junta.biblias_qtd.valor, junta.oferta_centavos.valor]).toEqual([1, 5, 200])
    expect(junta.presencas.map((p) => [p.membro_id, p.presente])).toEqual([
      ['a1', false],
      ['a3', true],
      ['a2', true],
    ])
    expect(mesclar({ ...base, oferta_status: 'CONFIRMADA' }, local).oferta_centavos.valor).toBe(100)
    expect(mesclar(base, null)).toBe(base)
  })

  it('marca, soma e monta o envio completo', () => {
    let chamada = chamadaVazia('c1', HOJE)
    chamada = marcarPresenca(chamada, 'a1', true, AGORA)
    chamada = marcarPresenca(chamada, 'a1', false, AGORA)
    expect(chamada.presencas).toEqual([
      { membro_id: 'a1', presente: false, updated_at: '2026-12-14T12:00:00.001Z' },
    ])
    chamada = marcarPresenca(chamada, 'a1', true, AGORA)
    expect(contarPresentes(chamada, alunos)).toBe(1)
    expect(definirValor(chamada, 'visitantes_qtd', 0, AGORA)).toBe(chamada)
    chamada = definirValor(chamada, 'visitantes_qtd', 20_000, AGORA)
    chamada = definirValor(chamada, 'biblias_qtd', 2.7, AGORA)
    chamada = definirValor(chamada, 'oferta_centavos', 2_000_000, AGORA)
    expect([chamada.visitantes_qtd.valor, chamada.biblias_qtd.valor]).toEqual([10_000, 2])
    const envio = montarEnvio(chamada, alunos) as { presencas: { presente: boolean; updated_at: string }[] }
    expect(envio.presencas[1]).toEqual({ membro_id: 'a2', presente: false, updated_at: EPOCA })
    expect(envio.presencas[0]!.presente).toBe(true)
    expect(Object.keys(envio)).toEqual(['presencas', 'visitantes_qtd', 'biblias_qtd', 'oferta_centavos'])
    expect(proximoInstante(null, AGORA)).toBe(AGORA.toISOString())
  })

  it.each([
    ['', 0],
    ['12', 1200],
    ['R$ 12,5', 1250],
    ['1.234,56', 123456],
    ['10.50', 1050],
    ['abc', null],
    ['1,234', null],
    ['999999999999999999', null],
  ])('converte "%s" em centavos', (texto, centavos) => {
    expect(paraCentavos(texto)).toBe(centavos)
  })

  it('formata valores, datas e caminhos', () => {
    expect(centavosParaTexto(1250)).toBe('12,50')
    expect(centavosParaTexto(0)).toBe('')
    expect(dataDeHoje(new Date('2026-12-14T02:00:00Z'))).toBe('2026-12-13')
    expect(lerCaminho(caminhoChamada('c1', HOJE))).toEqual({ classeId: 'c1', data: HOJE })
    expect(lerCaminho('/membros')).toBeNull()
  })

  it('valida o cadastro da classe e busca candidatos', () => {
    expect(validarClasse(formularioVazio())).toEqual({
      nome: 'errors.ERR_CLASSE_NOME_INVALIDO',
      professor_id: 'errors.ERR_PROFESSOR_INVALIDO',
    })
    expect(validarClasse({ ...formularioVazio(), nome: 'x'.repeat(81), professor_id: 'p1' })).toHaveProperty('nome')
    expect(paraDados({ nome: ' Jovens ', faixa_etaria: ' ', professor_id: 'p1', ativa: false })).toEqual({
      nome: 'Jovens',
      faixa_etaria: null,
      professor_id: 'p1',
      ativa: false,
    })
    expect(separarProfessores(pessoas).professores.map((p) => p.id)).toEqual(['p1'])
    expect(candidatos(pessoas, alunos, 'p')).toEqual([])
    expect(candidatos(pessoas, alunos, 'péssoa').map((p) => p.id)).toEqual(['p2'])
  })
})

describe('offline', () => {
  it('usa o pacote do aparelho sem rede e repassa outros erros', async () => {
    env.rede.online = false
    expect(await carregarTurmas(env.deps)).toBeNull()
    expect(await carregarChamada(env.deps, 'c1', HOJE)).toBeNull()

    await prepararPacote(env.deps)
    expect((await carregarTurmas(env.deps))?.origem).toBe('aparelho')
    expect(await carregarChamada(env.deps, 'outra', HOJE)).toBeNull()
    expect((await carregarChamada(env.deps, 'c1', HOJE))?.chamada.registrada).toBe(false)

    env.rede.online = true
    env.repo.listarClasses.mockRejectedValueOnce(offline())
    expect((await carregarTurmas(env.deps))?.origem).toBe('aparelho')
    for (const erro of [new ApiError('ERR_NAO_AUTENTICADO', 401), new ApiError('ERR_ACESSO_NEGADO', 403), new Error('x')]) {
      env.repo.listarClasses.mockRejectedValueOnce(erro)
      await expect(carregarTurmas(env.deps)).rejects.toBe(erro)
    }
  })

  it('usa a chamada do pacote sem rede e devolve só os avisos do próprio envio', async () => {
    env.repo.pacote.mockResolvedValueOnce(pacote([registrada()]))
    await prepararPacote(env.deps)
    env.rede.online = false
    expect((await carregarChamada(env.deps, 'c1', HOJE))?.chamada.registrada).toBe(true)

    await salvarChamada(env.deps, registrada({ data_aula: '2026-12-06' }), alunos)
    env.rede.online = true
    env.sender.mockResolvedValueOnce({ chamada: registrada(), warnings: ['WARN_DE_OUTRA_AULA'] })
    expect(await salvarChamada(env.deps, registrada(), alunos)).toEqual({ situacao: 'enviada', avisos: [] })
  })

  it('salva sem rede, mostra a pendência e envia uma única vez depois', async () => {
    await prepararPacote(env.deps)
    env.rede.online = false
    const chamada = marcarPresenca(chamadaVazia('c1', HOJE), 'a1', true, AGORA)
    expect(await salvarChamada(env.deps, chamada, alunos)).toEqual({ situacao: 'pendente' })
    expect(env.sender).not.toHaveBeenCalled()
    expect(await listarPendencias(env.deps)).toMatchObject([
      { classeNome: 'Adultos', data: HOJE, status: 'pendente' },
    ])
    expect((await carregarChamada(env.deps, 'c1', HOJE))?.chamada.presencas).toHaveLength(1)

    // De volta à rede, antes do envio: a marcação local continua por cima do servidor.
    env.rede.online = true
    const lida = await carregarChamada(env.deps, 'c1', HOJE)
    expect(lida?.origem).toBe('servidor')
    expect(lida?.chamada.presencas).toHaveLength(1)
    await env.outbox.flush(env.sender)
    expect(env.sender).toHaveBeenCalledOnce()
    expect((await carregarChamada(env.deps, 'c1', HOJE))?.chamada.presencas).toEqual([])
  })

  it('devolve a recusa imediata e substitui itens recusados pelo novo envio', async () => {
    const chamada = registrada()
    env.sender.mockRejectedValueOnce(recusa())
    expect(await salvarChamada(env.deps, chamada, alunos)).toEqual({
      situacao: 'recusada',
      codigo: 'ERR_ALUNO_NAO_MATRICULADO',
    })
    expect(await env.outbox.count()).toBe(0)

    env.rede.online = false
    await salvarChamada(env.deps, chamada, alunos)
    env.rede.online = true
    env.sender.mockRejectedValueOnce(recusa())
    await env.outbox.flush(env.sender)
    env.sender.mockResolvedValueOnce({ chamada, warnings: ['WARN_OFERTA_JA_CONFIRMADA'] })
    expect(await salvarChamada(env.deps, chamada, alunos)).toEqual({
      situacao: 'enviada',
      avisos: ['WARN_OFERTA_JA_CONFIRMADA'],
    })
    expect(await env.outbox.count()).toBe(0)
  })

  it('aplica a resposta do envio sem perder marcações ainda na fila', async () => {
    env.rede.online = false
    const local = marcarPresenca(registrada(), 'a1', true, AGORA)
    await salvarChamada(env.deps, local, alunos)
    const [item] = await env.outbox.detalhes()
    const resposta = { chamada: registrada(), warnings: [] }
    const outro = { ...item!, id: 'outro' }
    await aplicarResposta(env.deps, outro, item!.request, resposta)
    expect((await carregarChamada(env.deps, 'c1', HOJE)) ?? null).toBeNull()
    expect(await env.cache.get<Chamada>(`ebd.chamada:u1:c1:${HOJE}`)).toMatchObject({ presencas: local.presencas })
    await aplicarResposta(env.deps, item!, item!.request, resposta)
    expect(await env.cache.get<Chamada>(`ebd.chamada:u1:c1:${HOJE}`)).toMatchObject({ presencas: [] })
    await aplicarResposta(env.deps, { ...item!, type: 'outro' }, item!.request, {})
    await aplicarResposta(env.deps, item!, { method: 'PUT', path: '/x' }, {})
  })

  it('lista somente itens de chamada, mesmo sem pacote', async () => {
    env.rede.online = false
    await env.outbox.enqueue('outro', { method: 'POST', path: '/x' })
    await env.outbox.enqueue(TIPO_CHAMADA, { method: 'PUT', path: '/errado' })
    await env.outbox.enqueue(TIPO_CHAMADA, { method: 'PUT', path: caminhoChamada('c9', HOJE) })
    expect(await listarPendencias(env.deps)).toMatchObject([{ classeId: 'c9', classeNome: '' }])
  })
})

function sessao(perfil: Perfil) {
  const session = createSession()
  const gerencia = perfil === 'Admin' ? ['EbdGerenciar'] : []
  session.ativar(
    {
      usuario: { id: 'u1', nome_exibicao: 'Exemplo' },
      perfil,
      permissoes: ['EbdConsultar', 'EbdRegistrarChamada', ...gerencia].map((acao) => ({ acao, escopo: 'Global' })),
      expires_at: T1,
      device_expires_at: T1,
    },
    {} as CryptoKey,
  )
  return session
}

describe('useClassesViewModel', () => {
  it('lista as ativas, revela as inativas e avisa quando não há pacote', async () => {
    const vm = useClassesViewModel({ deps: env.deps, session: sessao('Admin'), tr })
    await vm.carregar()
    expect([vm.gerencia.value, vm.registra.value, vm.inativas.value]).toEqual([true, true, 1])
    expect(vm.classes.value).toHaveLength(1)
    vm.mostrarInativas.value = true
    expect(vm.classes.value).toHaveLength(2)

    env.rede.online = false
    await vm.carregar()
    expect(vm.semPacote.value).toBe(true)

    env.rede.online = true
    env.repo.listarClasses.mockRejectedValueOnce(new ApiError('ERR_ACESSO_NEGADO', 403))
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_ACESSO_NEGADO')
  })
})

describe('useChamadaViewModel', () => {
  const criar = (dataInicial?: string) => useChamadaViewModel({ deps: env.deps, tr, classeId: 'c1', dataInicial })

  it('marca, ajusta e salva on-line', async () => {
    const vm = criar('2099-01-01')
    expect(vm.data.value).toBe(HOJE)
    // Antes de carregar, as ações não fazem nada.
    vm.alternar('a1')
    vm.marcarTodos()
    vm.definir('biblias_qtd', 1)
    await vm.salvar()
    expect([vm.presentes.value, vm.presente('a1'), vm.ofertaConfirmada.value]).toEqual([0, false, false])

    await vm.carregar()
    expect([vm.estado.value, vm.alterada.value]).toEqual(['nova', false])
    vm.definir('biblias_qtd', 0)
    expect(vm.alterada.value).toBe(false)
    vm.alternar('a1')
    vm.marcarTodos()
    vm.alternar('a2')
    expect(vm.presentes.value).toBe(1)
    vm.definir('visitantes_qtd', 2)
    vm.digitarOferta('x')
    expect(vm.ofertaInvalida.value).toBe(true)
    await vm.salvar()
    expect(env.sender).not.toHaveBeenCalled()

    vm.digitarOferta('12,50')
    expect(vm.chamada.value?.oferta_centavos.valor).toBe(1250)
    const salva = registrada({ oferta_centavos: { valor: 1250, updated_at: T1 }, oferta_status: 'CONFIRMADA' })
    env.sender.mockResolvedValueOnce({ chamada: salva, warnings: ['WARN_OFERTA_JA_CONFIRMADA'] })
    env.repo.obterChamada.mockResolvedValueOnce({ ...salva, classe, alunos })
    await vm.salvar()
    expect([vm.estado.value, vm.alterada.value, vm.ofertaTexto.value]).toEqual(['enviada', false, '12,50'])
    expect(vm.avisos.value).toEqual(['ebd.avisos.WARN_OFERTA_JA_CONFIRMADA'])
    expect(vm.ofertaConfirmada.value).toBe(true)
    vm.encerrar()
  })

  it('troca de data somente para datas válidas e diferentes', async () => {
    const vm = criar('2026-12-07')
    await vm.carregar()
    env.repo.obterChamada.mockClear()
    vm.mudarData('')
    vm.mudarData('2099-01-01')
    vm.mudarData('2026-12-07')
    expect(env.repo.obterChamada).not.toHaveBeenCalled()
    vm.mudarData(HOJE)
    await assentar()
    expect(env.repo.obterChamada).toHaveBeenCalledExactlyOnceWith('c1', HOJE)
  })

  it('mostra pendência sem rede e conclui quando a fila envia em segundo plano', async () => {
    await prepararPacote(env.deps)
    env.rede.online = false
    const vm = criar()
    await vm.carregar()
    expect(vm.origem.value).toBe('aparelho')
    vm.alternar('a1')
    await vm.salvar()
    await assentar()
    expect(vm.estado.value).toBe('pendente')

    const outra = criar()
    await outra.carregar()
    expect(outra.estado.value).toBe('pendente')

    env.rede.online = true
    env.repo.obterChamada.mockResolvedValue({ ...registrada(), classe, alunos })
    await env.outbox.flush(env.sender)
    await assentar()
    expect([vm.estado.value, outra.estado.value]).toEqual(['enviada', 'enviada'])
    vm.encerrar()
    outra.encerrar()
  })

  it('não sobrescreve alterações não salvas quando a fila termina', async () => {
    await prepararPacote(env.deps)
    env.rede.online = false
    const vm = criar()
    await vm.carregar()
    vm.alternar('a1')
    await vm.salvar()
    vm.alternar('a2')
    env.rede.online = true
    env.sender.mockRejectedValueOnce(recusa())
    await env.outbox.flush(env.sender)
    await assentar()
    expect(vm.estado.value).toBe('falhou')
    const [item] = await env.outbox.list()
    await env.outbox.discard(item!.id)
    await assentar()
    expect([vm.estado.value, vm.presentes.value]).toEqual(['enviada', 2])
    // Mudança na fila sem pendência anterior não altera a situação.
    await env.outbox.enqueue('outro', { method: 'POST', path: '/x' })
    await assentar()
    expect(vm.estado.value).toBe('enviada')
    vm.encerrar()
  })

  it('informa falta de pacote, recusa do servidor e erros', async () => {
    env.rede.online = false
    const vm = criar()
    await vm.carregar()
    expect([vm.semPacote.value, vm.chamada.value]).toEqual([true, null])

    env.rede.online = true
    env.repo.obterChamada.mockRejectedValueOnce(new ApiError('ERR_NAO_ENCONTRADO', 404))
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_NAO_ENCONTRADO')

    await vm.carregar()
    env.sender.mockRejectedValueOnce(new ApiError('ERR_DESCONHECIDO', 422))
    await vm.salvar()
    expect(vm.erro.value?.key).toBe('errors.generico')

    // A segunda chamada de `salvar` durante um envio é ignorada.
    const primeira = vm.salvar()
    await vm.salvar()
    await primeira
    expect(env.sender).toHaveBeenCalledTimes(2)

    vi.spyOn(env.cache, 'put').mockRejectedValueOnce(new Error('disco'))
    await vm.salvar()
    expect([vm.erro.value?.key, vm.salvando.value]).toEqual(['errors.generico', false])
    vm.encerrar()
  })

  it('mantém o estado quando a releitura após o envio não acha a turma', async () => {
    const vm = criar()
    await vm.carregar()
    vm.alternar('a1')
    env.sender.mockImplementationOnce(async () => {
      env.rede.online = false
      return { chamada: registrada(), warnings: [] }
    })
    await vm.salvar()
    expect([vm.estado.value, vm.presentes.value]).toEqual(['enviada', 1])
    vm.encerrar()
  })

  it('aplica somente a carga mais recente', async () => {
    const vm = criar('2026-12-07')
    env.repo.obterChamada.mockRejectedValueOnce(new ApiError('ERR_INTERNO', 403))
    const antiga = vm.carregar()
    const nova = vm.carregar()
    await Promise.all([antiga, nova])
    expect(vm.erro.value).toBeNull()
    const lenta = vm.carregar()
    const rapida = vm.carregar()
    await Promise.all([lenta, rapida])
    expect(vm.carregando.value).toBe(false)
    vm.encerrar()
  })
})

describe('useClasseViewModel', () => {
  const criar = (perfil: Perfil = 'Admin') =>
    useClasseViewModel({ repo: env.repo, session: sessao(perfil), tr, classeId: 'c1' })

  it('matricula e remove com confirmação', async () => {
    const vm = criar()
    await vm.carregar()
    await vm.carregar()
    expect(env.repo.pessoas).toHaveBeenCalledOnce()
    vm.busca.value = 'nova'
    expect(vm.sugestoes.value.map((p) => p.id)).toEqual(['p2'])
    const primeira = vm.matricular(pessoas[2]!)
    await vm.matricular(pessoas[2]!)
    await primeira
    expect(env.repo.matricular).toHaveBeenCalledExactlyOnceWith('c1', 'p2')
    expect(vm.busca.value).toBe('')

    await vm.confirmarRemocao()
    expect(env.repo.desmatricular).not.toHaveBeenCalled()
    vm.removendo.value = alunos[0]!
    env.repo.desmatricular.mockRejectedValueOnce(offline())
    await vm.confirmarRemocao()
    expect([vm.erro.value?.key, vm.removendo.value]).toEqual(['errors.ERR_OFFLINE', null])
  })

  it('professor não busca membros e erros aparecem', async () => {
    const vm = criar('ProfessorEBD')
    expect(vm.sugestoes.value).toEqual([])
    await vm.carregar()
    expect([vm.gerencia.value, vm.registra.value]).toEqual([false, true])
    expect(env.repo.pessoas).not.toHaveBeenCalled()
    env.repo.historico.mockRejectedValueOnce(offline())
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
  })
})

describe('useClasseFormViewModel', () => {
  const criar = (classeId?: string) => {
    const aoSalvar = vi.fn()
    return { aoSalvar, ...useClasseFormViewModel({ repo: env.repo, tr, classeId, aoSalvar }) }
  }

  it('cria depois de validar', async () => {
    const vm = criar()
    await vm.carregar()
    expect(vm.opcoes.value.outros).toHaveLength(2)
    expect(await vm.salvar()).toBe(false)
    expect(vm.erros.value.nome).toBeTruthy()
    Object.assign(vm.form, { nome: 'Jovens', professor_id: 'p1' })
    const primeira = vm.salvar()
    expect(await vm.salvar()).toBe(false)
    expect(await primeira).toBe(true)
    expect(vm.aoSalvar).toHaveBeenCalledExactlyOnceWith('nova')
  })

  it('edita a classe e mostra erros do servidor', async () => {
    env.repo.obterClasse.mockResolvedValueOnce({ ...classe, faixa_etaria: null, alunos })
    const vm = criar('c1')
    await vm.carregar()
    expect([vm.form.nome, vm.form.faixa_etaria]).toEqual(['Adultos', ''])
    expect(await vm.salvar()).toBe(true)
    expect(vm.aoSalvar).toHaveBeenCalledWith('c1')

    env.repo.atualizarClasse.mockRejectedValueOnce(
      new ApiError('ERR_VALIDACAO', 422, {}, [{ field: 'professor_id', code: 'ERR_PROFESSOR_INVALIDO' }]),
    )
    expect(await vm.salvar()).toBe(false)
    expect(vm.erros.value.professor_id).toBe('errors.ERR_PROFESSOR_INVALIDO')

    env.repo.pessoas.mockRejectedValueOnce(offline())
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
  })
})

describe('useFolhaViewModel', () => {
  it('carrega a data pedida ou a de hoje', async () => {
    const vm = useFolhaViewModel({ deps: env.deps, tr, classeId: 'c1' })
    await vm.carregar()
    expect([vm.dia, vm.turma.value?.alunos.length, vm.carregando.value]).toEqual([HOJE, 2, false])

    env.rede.online = false
    const sem = useFolhaViewModel({ deps: env.deps, tr, classeId: 'c9', data: '2026-12-07' })
    await sem.carregar()
    expect([sem.dia, sem.turma.value]).toEqual(['2026-12-07', null])

    env.rede.online = true
    env.repo.obterChamada.mockRejectedValueOnce(new ApiError('ERR_NAO_ENCONTRADO', 404))
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_NAO_ENCONTRADO')
  })
})

describe('usePendenciasViewModel', () => {
  it('reenvia, descarta com confirmação e acompanha a fila', async () => {
    const aoDescartar = vi.fn()
    const vm = usePendenciasViewModel({ deps: env.deps, tr, aoDescartar })
    env.rede.online = false
    await salvarChamada(env.deps, registrada(), alunos)
    await assentar()
    expect(vm.itens.value).toHaveLength(1)

    const primeira = vm.enviar()
    await vm.enviar()
    await primeira
    expect(vm.itens.value).toHaveLength(1)

    env.rede.online = true
    env.sender.mockRejectedValueOnce(recusa())
    await vm.enviar()
    expect(vm.itens.value[0]!.status).toBe('falhou')
    env.sender.mockRejectedValueOnce(recusa())
    await vm.enviar(vm.itens.value[0]!.id)
    expect(vm.itens.value[0]!.status).toBe('falhou')

    await vm.confirmarDescarte()
    expect(aoDescartar).not.toHaveBeenCalled()
    vm.descartando.value = vm.itens.value[0]!
    await vm.confirmarDescarte()
    expect([vm.itens.value.length, vm.descartando.value]).toEqual([0, null])
    expect(aoDescartar).toHaveBeenCalledOnce()

    await vm.enviar()
    expect(vm.itens.value).toEqual([])
    vm.encerrar()

    const semRetorno = usePendenciasViewModel({ deps: env.deps, tr })
    env.rede.online = false
    await salvarChamada(env.deps, registrada(), alunos)
    await semRetorno.carregar()
    semRetorno.descartando.value = semRetorno.itens.value[0]!
    await semRetorno.confirmarDescarte()
    expect(semRetorno.itens.value).toEqual([])
    semRetorno.encerrar()
  })
})

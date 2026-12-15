/** Células: regras e ViewModels. */
import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession, type Permissao } from '@/shared/session/session'
import { tr } from '@/testing/fakes'
import {
  type CelulaDetalhe,
  type CelulasRepository,
  createCelulasRepository,
  type Reuniao,
} from './repository/celulas.repository'
import {
  celulaVazia,
  ordenarLideres,
  reuniaoNaData,
  ultimoEncontro,
  validarCelula,
} from './use-cases/celulas'
import { useCelulaViewModel } from './viewmodels/useCelula.viewmodel'
import { useCelulaFormViewModel } from './viewmodels/useCelulaForm.viewmodel'
import { useCelulasViewModel } from './viewmodels/useCelulas.viewmodel'
import { useReuniaoViewModel } from './viewmodels/useReuniao.viewmodel'

const celula: CelulaDetalhe = {
  id: 'g1',
  nome: 'Grupo Vida',
  lider_id: 'l1',
  lider_nome: 'Exemplo 5',
  anfitriao_nome: 'Casa Exemplo',
  dia_semana: 3,
  horario: '20:00',
  ativa: true,
  total_membros: 1,
  membros: [{ membro_id: 'a1', nome: 'Pessoa Exemplo 10' }],
}
const reuniao: Reuniao = {
  id: 'r1',
  data_reuniao: '2026-12-02',
  presentes_qtd: 7,
  visitantes_qtd: 1,
  oferta_centavos: 2550,
  pedidos_oracao: null,
}
const pessoas = [
  { id: 'a1', nome_completo: 'Pessoa Exemplo 10', perfil: 'Membro' as const },
  { id: 'a2', nome_completo: 'Pessoa Nova', perfil: 'Membro' as const },
  { id: 'l1', nome_completo: 'Zeca Líder', perfil: 'LiderCelula' as const },
]
const AGORA = () => new Date('2026-12-14T12:00:00Z')

function fakeRepo() {
  return {
    listar: vi.fn(async () => [celula]),
    obter: vi.fn(async () => celula),
    criar: vi.fn(async () => ({ id: 'nova' })),
    atualizar: vi.fn(async () => undefined),
    adicionar: vi.fn(async () => undefined),
    remover: vi.fn(async () => undefined),
    reunioes: vi.fn(async () => [reuniao]),
    registrar: vi.fn(async () => ({ id: 'r2' })),
    corrigir: vi.fn(async () => undefined),
    pessoas: vi.fn(async () => pessoas),
  } satisfies CelulasRepository
}

function sessao(permissoes: Permissao[]) {
  const session = createSession()
  session.ativar(
    { usuario: { id: 'l1', nome_exibicao: 'Exemplo 5' }, perfil: 'Admin', permissoes, expires_at: '', device_expires_at: '' },
    {} as CryptoKey,
  )
  return session
}
const admin = () =>
  sessao([
    { acao: 'CelulaGerenciar', escopo: 'Global' },
    { acao: 'CelulaRegistrarReuniao', escopo: 'Global' },
  ])
const lider = () => sessao([{ acao: 'CelulaRegistrarReuniao', escopo: 'SuaCelula' }])
const duplicada = () => new ApiError('ERR_REUNIAO_DUPLICADA', 409)

describe('regras', () => {
  it('valida o grupo, ordena líderes e sugere a data do encontro', () => {
    expect(Object.keys(validarCelula({ ...celulaVazia(), horario: '' }))).toEqual([
      'nome',
      'lider_id',
      'anfitriao_nome',
      'horario',
    ])
    expect(validarCelula(celula)).toEqual({})
    expect(ordenarLideres(pessoas).map((p) => p.id)).toEqual(['l1', 'a1', 'a2'])
    // 14/12/2026 é segunda: a última quarta foi dia 9; na própria quarta, hoje.
    expect(ultimoEncontro(3, '2026-12-14')).toBe('2026-12-09')
    expect(ultimoEncontro(1, '2026-12-14')).toBe('2026-12-14')
  })

  it('preenche o formulário com a reunião da data', () => {
    expect(reuniaoNaData([reuniao], '2026-12-02')).toMatchObject({ id: 'r1', dados: { pedidos_oracao: '' } })
    expect(reuniaoNaData([{ ...reuniao, pedidos_oracao: 'x' }], '2026-12-02').dados.pedidos_oracao).toBe('x')
    expect(reuniaoNaData([reuniao], '2026-12-09')).toMatchObject({ id: null, dados: { presentes_qtd: 0 } })
  })

  it('o repositório usa os endpoints do módulo', async () => {
    const fetch = vi.fn<(url: RequestInfo | URL) => Promise<Response>>(async () => new Response(JSON.stringify({ items: [], total: 0 }), { status: 200 }))
    const repo = createCelulasRepository(createApiClient({ fetch, devUserId: () => null }))
    await repo.listar()
    await repo.obter('g1')
    await repo.criar(celula)
    await repo.atualizar('g1', celula)
    await repo.adicionar('g1', 'a1')
    await repo.remover('g1', 'a1')
    await repo.reunioes('g1')
    await repo.registrar('g1', reuniao)
    await repo.corrigir('g1', 'r1', reuniao)
    await repo.pessoas()
    const urls = fetch.mock.calls.map(([url]) => String(url))
    expect(urls).toHaveLength(10)
    expect(urls[8]).toContain('/celulas/g1/reunioes/r1')
  })
})

describe('useCelulasViewModel', () => {
  it('lista e informa o que o usuário pode', async () => {
    const vm = useCelulasViewModel({ repo: fakeRepo(), session: lider(), tr })
    await vm.carregar()
    expect(vm.visiveis.value).toHaveLength(1)
    expect(vm.temInativas.value).toBe(false)
    expect([vm.gerencia.value, vm.registra.value, vm.carregando.value]).toEqual([false, true, false])
  })

  it('esconde os grupos inativos até pedir', async () => {
    const repo = fakeRepo()
    repo.listar.mockResolvedValueOnce([celula, { ...celula, id: 'g2', ativa: false }])
    const vm = useCelulasViewModel({ repo, session: admin(), tr })
    await vm.carregar()
    expect([vm.visiveis.value.length, vm.temInativas.value]).toEqual([1, true])
    vm.mostrarInativas.value = true
    expect(vm.visiveis.value).toHaveLength(2)
  })

  it('mostra o erro', async () => {
    const repo = fakeRepo()
    repo.listar.mockRejectedValueOnce(new Error('x'))
    const vm = useCelulasViewModel({ repo, session: admin(), tr })
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.generico')
  })
})

describe('useCelulaFormViewModel', () => {
  it('cria depois de validar', async () => {
    const repo = fakeRepo()
    const aoConcluir = vi.fn()
    const vm = useCelulaFormViewModel({ repo, tr, aoConcluir })
    await vm.carregar()
    expect(vm.lideres.value[0]!.id).toBe('l1')
    expect(await vm.salvar()).toBe(false)
    Object.assign(vm.form, { nome: 'Grupo Paz', lider_id: 'l1', anfitriao_nome: 'Salão' })
    expect(await vm.salvar()).toBe(true)
    expect(aoConcluir).toHaveBeenCalledWith('nova')
  })

  it('edita o grupo existente', async () => {
    const repo = fakeRepo()
    const aoConcluir = vi.fn()
    const vm = useCelulaFormViewModel({ repo, tr, celulaId: 'g1', aoConcluir })
    await vm.carregar()
    expect(vm.form.nome).toBe('Grupo Vida')
    expect(await vm.salvar()).toBe(true)
    expect(repo.atualizar).toHaveBeenCalled()
    expect(aoConcluir).toHaveBeenCalledWith('g1')
  })
})

describe('useCelulaViewModel', () => {
  it('quem gerencia busca, adiciona e remove participantes', async () => {
    const repo = fakeRepo()
    const vm = useCelulaViewModel({ repo, session: admin(), tr, celulaId: 'g1' })
    expect(vm.sugestoes.value).toEqual([])
    expect([vm.gerencia.value, vm.registra.value]).toEqual([true, true])
    await vm.carregar()
    vm.busca.value = 'pessoa'
    expect(vm.sugestoes.value.map((p) => p.id)).toEqual(['a2'])
    repo.adicionar.mockRejectedValueOnce(new ApiError('ERR_PARTICIPANTE_INVALIDO', 422))
    await vm.adicionar(pessoas[1]!)
    expect(vm.busca.value).toBe('pessoa')
    await vm.adicionar(pessoas[1]!)
    expect(vm.busca.value).toBe('')
    await vm.confirmarRemocao()
    expect(repo.remover).not.toHaveBeenCalled()
    vm.removendo.value = celula.membros[0]!
    await vm.confirmarRemocao()
    expect(repo.remover).toHaveBeenCalledWith('g1', 'a1')
  })

  it('o líder não carrega a lista de membros da igreja', async () => {
    const repo = fakeRepo()
    const vm = useCelulaViewModel({ repo, session: lider(), tr, celulaId: 'g1' })
    await vm.carregar()
    expect(repo.pessoas).not.toHaveBeenCalled()
    expect(vm.reunioes.value).toHaveLength(1)
  })
})

describe('useReuniaoViewModel', () => {
  async function montar(dataInicial?: string, repo = fakeRepo()) {
    const aoConcluir = vi.fn()
    const vm = useReuniaoViewModel({ repo, tr, celulaId: 'g1', dataInicial, agora: AGORA, aoConcluir })
    await vm.carregar()
    return { vm, repo, aoConcluir }
  }

  it('sugere o último encontro e registra', async () => {
    const { vm, repo, aoConcluir } = await montar()
    expect(vm.form.data_reuniao).toBe('2026-12-09')
    expect(vm.corrigindo.value).toBe(false)
    Object.assign(vm.form, { presentes_qtd: 8, pedidos_oracao: '  ' })
    vm.ofertaTexto.value = '12,50'
    expect(vm.ofertaInvalida.value).toBe(false)
    expect(await vm.salvar()).toBe(true)
    expect(repo.registrar).toHaveBeenCalledWith('g1', expect.objectContaining({ oferta_centavos: 1250, pedidos_oracao: null }))
    expect(aoConcluir).toHaveBeenCalled()
  })

  it('data já registrada abre a correção', async () => {
    const { vm, repo } = await montar('2026-12-02')
    expect([vm.corrigindo.value, vm.ofertaTexto.value, vm.form.presentes_qtd]).toEqual([true, '25,50', 7])
    vm.form.pedidos_oracao = ' Saúde '
    expect(await vm.salvar()).toBe(true)
    expect(repo.corrigir).toHaveBeenCalledWith('g1', 'r1', expect.objectContaining({ pedidos_oracao: 'Saúde' }))
    vm.mudarData('2026-12-09')
    expect([vm.corrigindo.value, vm.ofertaTexto.value]).toEqual([false, ''])
  })

  it('não envia data vazia, futura nem oferta inválida', async () => {
    const { vm, repo } = await montar()
    vm.form.data_reuniao = ''
    vm.ofertaTexto.value = 'abc'
    expect(await vm.salvar()).toBe(false)
    expect(Object.keys(vm.erros.value)).toEqual(['data_reuniao', 'oferta_centavos'])
    vm.form.data_reuniao = '2026-12-15'
    vm.ofertaTexto.value = ''
    expect(await vm.salvar()).toBe(false)
    expect(vm.erros.value.data_reuniao).toBe('errors.ERR_DATA_REUNIAO_FUTURA')
    expect(repo.registrar).not.toHaveBeenCalled()
  })

  it('duplicidade relê o histórico e passa a corrigir; outra recusa não', async () => {
    const { vm, repo } = await montar()
    repo.registrar.mockRejectedValueOnce(new ApiError('ERR_CELULA_INATIVA', 422))
    expect(await vm.salvar()).toBe(false)
    expect(repo.reunioes).toHaveBeenCalledTimes(1)

    repo.registrar.mockRejectedValueOnce(duplicada())
    repo.reunioes.mockResolvedValueOnce([{ ...reuniao, data_reuniao: '2026-12-09' }])
    expect(await vm.salvar()).toBe(false)
    expect(vm.corrigindo.value).toBe(true)
    expect(vm.erro.value?.key).toBe('errors.ERR_REUNIAO_DUPLICADA')

    vm.mudarData('2026-12-05')
    repo.registrar.mockRejectedValueOnce(duplicada())
    repo.reunioes.mockRejectedValueOnce(new ApiError('ERR_INDISPONIVEL', 503))
    await vm.salvar()
    expect(vm.erro.value?.key).toBe('errors.ERR_INDISPONIVEL')
  })
})

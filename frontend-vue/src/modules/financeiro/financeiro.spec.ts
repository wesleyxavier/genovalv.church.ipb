/** Financeiro: regras, repositório e ViewModels. */
import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession, type Permissao } from '@/shared/session/session'
import { tr } from '@/testing/fakes'
import {
  type Balancete,
  createFinanceiroRepository,
  type FinanceiroRepository,
  type Lancamento,
} from './repository/financeiro.repository'
import {
  anexarComprovante,
  chavePorConteudo,
  formatarCompetencia,
  formCompromisso,
  lancamentoVazio,
  MAX_COMPROVANTE_BYTES,
  paraCompromisso,
  paraNovoLancamento,
  rotuloCategoria,
  totalAtivo,
  validarArquivo,
  validarCompromisso,
  validarLancamento,
  valorComSinal,
} from './use-cases/financeiro'
import { useBalanceteViewModel } from './viewmodels/useBalancete.viewmodel'
import { useCompromissosViewModel } from './viewmodels/useCompromissos.viewmodel'
import { useLancamentoFormViewModel } from './viewmodels/useLancamentoForm.viewmodel'
import { useLancamentosViewModel } from './viewmodels/useLancamentos.viewmodel'
import { useResumoViewModel } from './viewmodels/useResumo.viewmodel'

const AGORA = () => new Date('2026-12-14T12:00:00Z')
const ONLINE = () => true
const OFFLINE = () => false

const fundos = [
  { id: 'fm', codigo: 'MISSOES', nome: 'Fundo de Missões' },
  { id: 'fg', codigo: 'GERAL', nome: 'Fundo Geral' },
]
const lancamento: Lancamento = {
  id: 'l1',
  competencia: '2026-12',
  tipo: 'ENTRADA',
  categoria: 'Dízimo',
  descricao: 'Entrada fictícia',
  valor_centavos: 1500,
  fundo_id: 'fg',
  fundo_nome: 'Fundo Geral',
  membro_nome: null,
  autor_nome: 'Exemplo 3',
  created_at: '2026-12-14T12:00:00Z',
  estorno_de: null,
  tipo_original: null,
  estornado: false,
  tem_comprovante: true,
}
const oferta = { id: 'o1', classe: 'Adultos', data_aula: '2026-12-13', valor_centavos: 3500 }
const compromisso = {
  id: 'c1',
  missionario_nome: 'Missionário Exemplo',
  campo_missionario: 'Campo Exemplo',
  valor_mensal_centavos: 180000,
  ativo: true,
}
const balancete = (extra: Partial<Balancete> = {}): Balancete => ({
  competencia: '2026-12',
  entradas_centavos: 1500,
  saidas_centavos: 0,
  saldo_anterior_centavos: 0,
  saldo_final_centavos: 1500,
  fundos: [],
  categorias: [],
  missoes: {
    total_compromissos_centavos: 0,
    arrecadado_centavos: 0,
    complemento_caixa_geral_centavos: 0,
    saldo_fundo_missoes_centavos: 0,
  },
  fechamento: null,
  ...extra,
})
const fechamento = {
  competencia: '2026-11',
  total_entradas_centavos: 1,
  total_saidas_centavos: 0,
  repasse_missoes_total_centavos: 0,
  complemento_caixa_missoes_centavos: 0,
  fechado_por_nome: 'Exemplo 3',
  fechado_em: '2026-12-01T12:00:00Z',
}

function arquivo(tipo = 'application/pdf', tamanho = 3): Blob {
  return { type: tipo, size: tamanho, arrayBuffer: async () => new TextEncoder().encode('abc').buffer } as Blob
}

function fakeRepo() {
  return {
    fundos: vi.fn(async () => fundos),
    balancete: vi.fn<FinanceiroRepository['balancete']>(async () => balancete()),
    fechamentos: vi.fn(async () => [fechamento]),
    fechar: vi.fn(async () => undefined),
    lancamentos: vi.fn(async () => ({ items: [lancamento], page: 1, page_size: 20, total: 1 })),
    lancar: vi.fn(async () => ({ id: 'novo' })),
    estornar: vi.fn(async () => ({ id: 'est' })),
    urlComprovante: vi.fn(async () => ({ url: '/api/_local-storage/a', expira_em: '' })),
    urlUpload: vi.fn(async () => ({ url: '/api/_local-storage/b', key: 'comprovantes/x/b.pdf', expira_em: '' })),
    enviarArquivo: vi.fn(async () => undefined),
    compromissos: vi.fn(async () => [compromisso]),
    salvarCompromisso: vi.fn(async () => undefined),
    ofertas: vi.fn(async () => [oferta]),
    confirmarOferta: vi.fn(async () => ({ id: 'l2' })),
    contribuintes: vi.fn(async () => [{ id: 'm1', nome_completo: 'Pessoa Exemplo 10', perfil: 'Membro' as const }]),
  } satisfies FinanceiroRepository
}

function sessao(acoes: string[]) {
  const session = createSession()
  const permissoes: Permissao[] = acoes.map((acao) => ({ acao, escopo: 'Global' }))
  session.ativar(
    { usuario: { id: 'u', nome_exibicao: 'Exemplo 3' }, perfil: 'Tesouraria', permissoes, expires_at: '', device_expires_at: '' },
    {} as CryptoKey,
  )
  return session
}
const tesouraria = () =>
  sessao(['FinanceiroLancar', 'FinanceiroConfirmarOferta', 'FinanceiroFecharMes', 'FinanceiroVerLancamentos'])
const secretaria = () => sessao([])

describe('regras', () => {
  it('competência, sinal e categoria', () => {
    expect(formatarCompetencia('2026-12')).toBe('dezembro de 2026')
    expect(formatarCompetencia('x')).toBe('')
    expect(valorComSinal(lancamento)).toBe(1500)
    expect(valorComSinal({ ...lancamento, tipo: 'SAIDA' })).toBe(-1500)
    expect(valorComSinal({ ...lancamento, tipo: 'ESTORNO', tipo_original: 'SAIDA' })).toBe(1500)
    expect(valorComSinal({ ...lancamento, tipo: 'ESTORNO', tipo_original: 'ENTRADA' })).toBe(-1500)
    expect(rotuloCategoria('OFERTA_EBD', tr)).toBe('financeiro.categorias.OFERTA_EBD')
    expect(rotuloCategoria('Dízimo', { ...tr, te: () => false })).toBe('Dízimo')
  })

  it('valida arquivo, lançamento e compromisso', () => {
    expect(validarArquivo(null)).toBeNull()
    expect(validarArquivo(arquivo('text/plain'))).toBe('errors.ERR_COMPROVANTE_TIPO')
    expect(validarArquivo(arquivo('image/png', 0))).toBe('errors.ERR_COMPROVANTE_TAMANHO')
    expect(validarArquivo(arquivo('image/png', MAX_COMPROVANTE_BYTES + 1))).toBe('errors.ERR_COMPROVANTE_TAMANHO')
    expect(validarArquivo(arquivo())).toBeNull()

    const vazio = { ...lancamentoVazio('ENTRADA', ''), valorTexto: 'abc' }
    expect(Object.keys(validarLancamento(vazio, arquivo('x'), '2026-12'))).toEqual([
      'valor_centavos',
      'fundo_id',
      'categoria',
      'descricao',
      'competencia',
      'comprovante',
    ])
    const futuro = { ...lancamentoVazio('SAIDA', '2027-01'), valorTexto: '1' }
    expect(validarLancamento(futuro, null, '2026-12').competencia).toBe('errors.ERR_COMPETENCIA_FUTURA')

    const form = { ...lancamentoVazio('ENTRADA', '2026-12'), valorTexto: '12,50', membro_id: 'm1', categoria: ' Oferta ' }
    expect(paraNovoLancamento(form)).toMatchObject({ valor_centavos: 1250, membro_id: 'm1', categoria: 'Oferta' })
    expect(paraNovoLancamento({ ...form, tipo: 'SAIDA', valorTexto: 'x' })).not.toHaveProperty('membro_id')
    expect(paraNovoLancamento({ ...form, tipo: 'SAIDA', valorTexto: 'x' }).valor_centavos).toBe(0)

    expect(Object.keys(validarCompromisso(formCompromisso()))).toEqual([
      'missionario_nome',
      'campo_missionario',
      'valor_mensal_centavos',
    ])
    expect(validarCompromisso(formCompromisso(compromisso))).toEqual({})
    expect(paraCompromisso(formCompromisso(compromisso))).toEqual({
      missionario_nome: 'Missionário Exemplo',
      campo_missionario: 'Campo Exemplo',
      valor_mensal_centavos: 180000,
      ativo: true,
    })
    expect(paraCompromisso({ ...formCompromisso(), valorTexto: 'x' }).valor_mensal_centavos).toBe(0)
    expect(totalAtivo([compromisso, { ...compromisso, ativo: false }])).toBe(180000)
  })

  it('envia o comprovante e calcula o SHA-256', async () => {
    const repo = fakeRepo()
    await expect(anexarComprovante(repo, arquivo())).resolves.toEqual({
      comprovante_key: 'comprovantes/x/b.pdf',
      comprovante_sha256: 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad',
    })
    expect(repo.urlUpload).toHaveBeenCalledWith('application/pdf', 3)
  })

  it('reaproveita a chave de idempotência enquanto o conteúdo não muda', () => {
    let n = 0
    const chave = chavePorConteudo(() => `k${++n}`)
    expect([chave([1]), chave([1]), chave([2])]).toEqual(['k1', 'k1', 'k2'])
  })

  it('o repositório usa os endpoints do módulo', async () => {
    const fetch = vi.fn<(url: RequestInfo | URL, init?: RequestInit) => Promise<Response>>(
      async () => new Response(JSON.stringify({ items: [], total: 0 }), { status: 200 }),
    )
    const enviar = vi.fn<typeof globalThis.fetch>(async () => new Response(null, { status: 204 }))
    const repo = createFinanceiroRepository(createApiClient({ fetch, devUserId: () => null }), enviar)
    await repo.fundos()
    await repo.balancete('2026-12')
    await repo.fechamentos()
    await repo.fechar('2026-11')
    await repo.lancamentos({ competencia: '2026-12', fundo_id: '', tipo: '', page: 1 })
    await repo.lancar(paraNovoLancamento(lancamentoVazio('ENTRADA', '2026-12')), 'chave-1')
    await repo.estornar('l1', 'motivo', 'chave-2')
    await repo.urlComprovante('l1')
    await repo.urlUpload('image/png', 1)
    await repo.compromissos()
    await repo.salvarCompromisso(compromisso)
    await repo.salvarCompromisso(compromisso, 'c1')
    await repo.ofertas()
    await repo.confirmarOferta('o1', 10)
    await repo.contribuintes()
    const chamadas = fetch.mock.calls.map(([url, init]) => `${init?.method} ${String(url)}`)
    expect(chamadas).toHaveLength(15)
    expect(chamadas[6]).toBe('POST /api/financeiro/lancamentos/l1/estorno')
    expect(chamadas[11]).toBe('PUT /api/financeiro/compromissos/c1')

    const blob = arquivo()
    await repo.enviarArquivo('/u', blob)
    expect(enviar).toHaveBeenCalledWith('/u', { method: 'PUT', headers: { 'content-type': 'application/pdf' }, body: blob })
    enviar.mockResolvedValueOnce(new Response(null, { status: 403 }))
    await expect(repo.enviarArquivo('/u', blob)).rejects.toMatchObject({ code: 'ERR_ARQUIVO_INVALIDO' })
    enviar.mockRejectedValueOnce(new TypeError('rede'))
    await expect(repo.enviarArquivo('/u', blob)).rejects.toMatchObject({ code: 'ERR_OFFLINE' })

    const global = vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(new Response(null, { status: 204 }))
    await createFinanceiroRepository(createApiClient()).enviarArquivo('/u', blob)
    expect(global).toHaveBeenCalled()
  })
})

describe('useResumoViewModel', () => {
  const montar = (repo = fakeRepo(), session = tesouraria(), online = ONLINE) =>
    useResumoViewModel({ repo, session, tr, agora: AGORA, online })

  it('carrega o mês e as ofertas de quem confirma', async () => {
    const repo = fakeRepo()
    const vm = montar(repo)
    await vm.carregar()
    expect([vm.resumo.value?.entradas_centavos, vm.ofertas.value.length, vm.carregando.value]).toEqual([1500, 1, false])
    expect([vm.lanca.value, vm.confirma.value, vm.veLancamentos.value]).toEqual([true, true, true])
    await vm.mudarMes('2026-11')
    expect(repo.balancete).toHaveBeenLastCalledWith('2026-11')
    await vm.mudarMes('')
    expect(vm.competencia.value).toBe('2026-12')
  })

  it('mês trocado durante a leitura é relido', async () => {
    const repo = fakeRepo()
    repo.balancete.mockImplementation(async (mes) => balancete({ competencia: mes }))
    const vm = montar(repo)
    const primeira = vm.carregar()
    await vm.mudarMes('2026-10')
    await primeira
    expect(vm.resumo.value?.competencia).toBe('2026-10')

    const tela = useBalanceteViewModel({ repo, session: tesouraria(), tr, agora: AGORA, online: ONLINE, imprimir: vi.fn() })
    const leitura = tela.carregar()
    await tela.mudarMes('2010-10')
    await leitura
    expect(tela.balancete.value?.competencia).toBe('2010-10')
    await tela.fechar()
    expect(repo.fechar).toHaveBeenCalledWith('2010-10')

    let n = 0
    const lista = useLancamentosViewModel({
      repo,
      session: tesouraria(),
      tr,
      agora: AGORA,
      online: ONLINE,
      gerarChave: () => `k${++n}`,
      baixar: vi.fn(),
    })
    const pagina = lista.filtrar('tipo', 'ENTRADA')
    await lista.filtrar('tipo', 'SAIDA')
    await pagina
    expect(repo.lancamentos).toHaveBeenLastCalledWith(expect.objectContaining({ tipo: 'SAIDA' }))
  })

  it('a secretaria não consulta ofertas', async () => {
    const repo = fakeRepo()
    const vm = montar(repo, secretaria())
    await vm.carregar()
    expect(repo.ofertas).not.toHaveBeenCalled()
  })

  it('confirma a oferta escolhida, somente com rede', async () => {
    const repo = fakeRepo()
    const vm = montar(repo)
    await vm.confirmar()
    vm.confirmando.value = oferta
    await vm.confirmar()
    expect(repo.confirmarOferta).toHaveBeenCalledWith('o1', 3500)
    expect(vm.confirmando.value).toBeNull()

    const semRede = montar(repo, tesouraria(), OFFLINE)
    semRede.confirmando.value = oferta
    await semRede.confirmar()
    expect(repo.confirmarOferta).toHaveBeenCalledTimes(1)
  })

  it('recusa relê a lista e mantém a mensagem; falha depois de confirmar não repete', async () => {
    const repo = fakeRepo()
    const vm = montar(repo)
    repo.confirmarOferta.mockRejectedValueOnce(new ApiError('ERR_OFERTA_ALTERADA', 409))
    vm.confirmando.value = oferta
    await vm.confirmar()
    expect(vm.erro.value?.key).toBe('errors.ERR_OFERTA_ALTERADA')
    expect(repo.ofertas).toHaveBeenCalledTimes(1)

    repo.confirmarOferta.mockRejectedValueOnce(new ApiError('ERR_OFERTA_JA_CONFIRMADA', 409))
    repo.balancete.mockRejectedValueOnce(new ApiError('ERR_INTERNO', 500))
    vm.confirmando.value = oferta
    await vm.confirmar()
    expect(vm.erro.value?.key).toBe('errors.ERR_INTERNO')

    repo.balancete.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    vm.confirmando.value = oferta
    await vm.confirmar()
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
    expect(repo.balancete).toHaveBeenCalledTimes(3)
  })
})

describe('useLancamentosViewModel', () => {
  function montar(repo = fakeRepo(), online = ONLINE) {
    const baixar = vi.fn()
    let n = 0
    const vm = useLancamentosViewModel({
      repo,
      session: tesouraria(),
      tr,
      agora: AGORA,
      online,
      gerarChave: () => `k${++n}`,
      baixar,
    })
    return { vm, repo, baixar }
  }

  it('lista, filtra e pagina', async () => {
    const { vm, repo } = montar()
    await vm.carregar()
    expect([vm.itens.value.length, vm.total.value, vm.tamanho.value, vm.lanca.value]).toEqual([1, 1, 20, true])
    await vm.paginar(2)
    expect(repo.lancamentos).toHaveBeenLastCalledWith(expect.objectContaining({ page: 2 }))
    await vm.filtrar('tipo', 'SAIDA')
    expect(repo.lancamentos).toHaveBeenLastCalledWith(expect.objectContaining({ tipo: 'SAIDA', page: 1 }))
    await vm.filtrar('competencia', '')
    expect(vm.filtro.competencia).toBe('2026-12')
    await vm.filtrar('competencia', '2026-10')
    expect(vm.filtro.competencia).toBe('2026-10')
  })

  it('estorna com justificativa e baixa o comprovante', async () => {
    const { vm, repo, baixar } = montar()
    expect(await vm.estornar()).toBe(false)
    vm.abrirEstorno(lancamento)
    expect(await vm.estornar()).toBe(false)
    expect(vm.erros.value.justificativa).toBe('errors.ERR_JUSTIFICATIVA_OBRIGATORIA')
    vm.justificativa.value = ' Valor errado '
    repo.estornar.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    expect(await vm.estornar()).toBe(false)
    expect(await vm.estornar()).toBe(true)
    expect(repo.estornar.mock.calls).toEqual([
      ['l1', 'Valor errado', 'k1'],
      ['l1', 'Valor errado', 'k1'],
    ])
    expect(vm.estornando.value).toBeNull()

    await vm.comprovante(lancamento)
    expect(baixar).toHaveBeenCalledWith('/api/_local-storage/a')
  })

  it('sem rede nada é enviado', async () => {
    const { vm, repo } = montar(fakeRepo(), OFFLINE)
    vm.abrirEstorno(lancamento)
    vm.justificativa.value = 'Motivo'
    expect(await vm.estornar()).toBe(false)
    await vm.comprovante(lancamento)
    expect(repo.estornar).not.toHaveBeenCalled()
    expect(repo.urlComprovante).not.toHaveBeenCalled()
  })
})

describe('useLancamentoFormViewModel', () => {
  async function montar(tipo?: string, online = ONLINE) {
    const repo = fakeRepo()
    const aoConcluir = vi.fn()
    let n = 0
    const vm = useLancamentoFormViewModel({
      repo,
      tr,
      tipo,
      agora: AGORA,
      online,
      gerarChave: () => `k${++n}`,
      aoConcluir,
    })
    await vm.carregar()
    return { vm, repo, aoConcluir }
  }
  const preencher = (vm: Awaited<ReturnType<typeof montar>>['vm']) =>
    Object.assign(vm.form, { valorTexto: '10', categoria: 'Dízimo', descricao: 'Entrada fictícia' })

  it('começa no Fundo Geral e no mês atual', async () => {
    const { vm } = await montar('SAIDA')
    expect([vm.form.tipo, vm.form.fundo_id, vm.form.competencia]).toEqual(['SAIDA', 'fg', '2026-12'])
    expect(vm.pessoas.value).toHaveLength(1)
    const semFundos = fakeRepo()
    semFundos.fundos.mockResolvedValueOnce([])
    const outro = useLancamentoFormViewModel({
      repo: semFundos,
      tr,
      agora: AGORA,
      online: ONLINE,
      gerarChave: () => 'k',
      aoConcluir: vi.fn(),
    })
    await outro.carregar()
    expect([outro.form.tipo, outro.form.fundo_id]).toEqual(['ENTRADA', ''])
  })

  it('valida antes de enviar', async () => {
    const { vm, repo } = await montar()
    expect(await vm.salvar()).toBe(false)
    expect(Object.keys(vm.erros.value)).toContain('valor_centavos')
    expect(repo.lancar).not.toHaveBeenCalled()
  })

  it('salva sem comprovante', async () => {
    const { vm, repo, aoConcluir } = await montar()
    preencher(vm)
    expect(await vm.salvar()).toBe(true)
    expect(repo.urlUpload).not.toHaveBeenCalled()
    expect(repo.lancar).toHaveBeenCalledWith(expect.objectContaining({ valor_centavos: 1000 }), 'k1')
    expect(aoConcluir).toHaveBeenCalled()
  })

  it('reenvio após falha não sobe o arquivo de novo nem troca a chave', async () => {
    const { vm, repo } = await montar()
    preencher(vm)
    vm.escolherArquivo(arquivo('text/plain'))
    expect(vm.erros.value.comprovante).toBe('errors.ERR_COMPROVANTE_TIPO')
    vm.escolherArquivo(arquivo())
    expect(vm.erros.value).toEqual({})
    repo.lancar.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    expect(await vm.salvar()).toBe(false)
    expect(await vm.salvar()).toBe(true)
    expect(repo.urlUpload).toHaveBeenCalledTimes(1)
    const chaves = repo.lancar.mock.calls.map((c) => (c as unknown[])[1])
    expect(chaves).toEqual(['k1', 'k1'])
    vm.escolherArquivo(null)
    expect(await vm.salvar()).toBe(true)
    expect(repo.lancar).toHaveBeenLastCalledWith(expect.not.objectContaining({ comprovante_key: expect.anything() }), 'k2')
  })

  it('sem rede nada é enviado', async () => {
    const { vm, repo } = await montar(undefined, OFFLINE)
    preencher(vm)
    expect(await vm.salvar()).toBe(false)
    expect(repo.lancar).not.toHaveBeenCalled()
  })
})

describe('useCompromissosViewModel', () => {
  const montar = (repo = fakeRepo(), online = ONLINE) =>
    useCompromissosViewModel({ repo, session: tesouraria(), tr, online })

  it('lista, cria e edita', async () => {
    const repo = fakeRepo()
    const vm = montar(repo)
    await vm.carregar()
    expect([vm.total.value, vm.gerencia.value, vm.carregando.value]).toEqual([180000, true, false])
    vm.abrir()
    expect(vm.aberto.value).toBe(true)
    expect(await vm.salvar()).toBe(false)
    Object.assign(vm.form, { missionario_nome: 'Projeto Exemplo', campo_missionario: 'Sertão', valorTexto: '1.200,00' })
    expect(await vm.salvar()).toBe(true)
    expect(repo.salvarCompromisso).toHaveBeenCalledWith(expect.objectContaining({ valor_mensal_centavos: 120000 }), undefined)
    expect(vm.aberto.value).toBe(false)
    vm.abrir(compromisso)
    expect(vm.form.valorTexto).toBe('1800,00')
    expect(await vm.salvar()).toBe(true)
    expect(repo.salvarCompromisso).toHaveBeenLastCalledWith(expect.anything(), 'c1')
  })

  it('sem rede não salva', async () => {
    const repo = fakeRepo()
    const vm = montar(repo, OFFLINE)
    vm.abrir(compromisso)
    expect(await vm.salvar()).toBe(false)
    expect(repo.salvarCompromisso).not.toHaveBeenCalled()
  })
})

describe('useBalanceteViewModel', () => {
  function montar(repo = fakeRepo(), session = tesouraria(), competenciaInicial?: string, online = ONLINE) {
    const imprimir = vi.fn()
    return useBalanceteViewModel({ repo, session, tr, competenciaInicial, agora: AGORA, online, imprimir })
  }

  it('mostra o mês e fecha uma vez', async () => {
    const repo = fakeRepo()
    const vm = montar(repo)
    expect(vm.podeFechar.value).toBe(false)
    await vm.carregar()
    expect([vm.podeFechar.value, vm.fechamentos.value.length]).toEqual([true, 1])
    repo.balancete.mockResolvedValueOnce(balancete({ fechamento }))
    vm.confirmando.value = true
    await vm.fechar()
    expect(repo.fechar).toHaveBeenCalledWith('2026-12')
    expect([vm.confirmando.value, vm.podeFechar.value]).toEqual([false, false])
    await vm.mudarMes('2026-11')
    expect(repo.balancete).toHaveBeenLastCalledWith('2026-11')
    await vm.mudarMes('')
    expect(vm.competencia.value).toBe('2026-12')
    vm.imprimir()
  })

  it('mês futuro, secretaria e falta de rede não fecham', async () => {
    const repo = fakeRepo()
    repo.balancete.mockResolvedValueOnce(balancete({ competencia: '2027-01' }))
    const futuro = montar(repo, tesouraria(), '2027-01')
    await futuro.carregar()
    expect(futuro.podeFechar.value).toBe(false)

    const vm = montar(repo, secretaria())
    await vm.carregar()
    expect(vm.podeFechar.value).toBe(false)

    const semRede = montar(repo, tesouraria(), undefined, OFFLINE)
    await semRede.fechar()
    await semRede.carregar()
    await semRede.fechar()
    expect(repo.fechar).not.toHaveBeenCalled()
  })
})

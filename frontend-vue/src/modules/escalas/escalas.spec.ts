// @vitest-environment node
/** Escalas: regras, consulta com o cache cifrado real e ViewModels. */
import { IDBFactory } from 'fake-indexeddb'
import { describe, expect, it, vi } from 'vitest'
import { createDbProvider } from '@/infrastructure/offline/indexeddb'
import { EncryptedCache, importKey } from '@/infrastructure/offline/indexeddb_cipher'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession, type Permissao } from '@/shared/session/session'
import { tr } from '@/testing/fakes'
import {
  type Candidato,
  createEscalasRepository,
  type Culto,
  type EscalasRepository,
  type ItemEscala,
  type Ministerio,
  type Pacote,
} from './repository/escalas.repository'
import { cultoVazio, itemVazio, porMinisterio, separarCandidatos, validarCulto, validarItem } from './use-cases/escalas'
import { carregarEscalas, type OfflineDeps, prepararPacote } from './use-cases/offline'
import { useCultoViewModel } from './viewmodels/useCulto.viewmodel'
import { useCultoFormViewModel } from './viewmodels/useCultoForm.viewmodel'
import { useEscalasViewModel } from './viewmodels/useEscalas.viewmodel'
import { useMinisteriosViewModel } from './viewmodels/useMinisterios.viewmodel'

const item: ItemEscala = {
  id: 'i1',
  ministerio: 'Louvor',
  funcao: 'Voz',
  membro_id: 'a1',
  nome: 'Exemplo 10',
  confirmado: false,
}
const culto: Culto = {
  id: 'c1',
  titulo: 'Culto da Noite',
  data_culto: '2026-12-20',
  horario_inicio: '19:00',
  horario_fim: '20:30',
  itens: [item],
}
const passado: Culto = { ...culto, id: 'c0', data_culto: '2026-12-13' }
const anterior: Culto = { ...culto, id: 'c-1', data_culto: '2026-12-07' }
const pacote: Pacote = { gerado_em: '2026-12-14T12:00:00Z', hoje: '2026-12-14', cultos: [anterior, passado, culto] }
const candidatos: Candidato[] = [
  { membro_id: 'a1', nome: 'Pessoa Exemplo 10', equipe: true, ocupado: 'Louvor' },
  { membro_id: 'a2', nome: 'Pessoa Exemplo 11', equipe: false, ocupado: null },
]
const ministerios: Ministerio[] = [{ nome: 'Louvor', lideres: [], membros: [{ membro_id: 'a1', nome: 'Exemplo 10' }] }]

function fakeRepo() {
  return {
    listar: vi.fn(async () => [culto]),
    obter: vi.fn(async () => culto),
    criarCulto: vi.fn(async () => ({ id: 'novo' })),
    atualizarCulto: vi.fn(async () => undefined),
    excluirCulto: vi.fn(async () => undefined),
    escalar: vi.fn(async () => ({ id: 'i2' })),
    alterarItem: vi.fn(async () => undefined),
    substituir: vi.fn(async () => undefined),
    remover: vi.fn(async () => undefined),
    candidatos: vi.fn(async () => candidatos),
    ministerios: vi.fn(async () => ministerios),
    vincular: vi.fn(async () => undefined),
    desvincular: vi.fn(async () => undefined),
    pacote: vi.fn(async () => pacote),
    pessoas: vi.fn(async () => [{ id: 'a2', nome_completo: 'Pessoa Exemplo 11', perfil: 'Membro' as const }]),
  } satisfies EscalasRepository
}

function sessao(permissoes: Permissao[]) {
  const session = createSession()
  session.ativar(
    { usuario: { id: 'u1', nome_exibicao: 'Exemplo 1' }, perfil: 'Admin', permissoes, expires_at: '', device_expires_at: '' },
    {} as CryptoKey,
  )
  return session
}
const admin = () =>
  sessao([
    { acao: 'CultoGerenciar', escopo: 'Global' },
    { acao: 'EscalaGerenciar', escopo: 'Global' },
    { acao: 'VinculoGerenciar', escopo: 'Global' },
  ])
const lider = () => sessao([{ acao: 'EscalaGerenciar', escopo: 'SeuMinisterio' }])

async function ambiente() {
  const key = await importKey(btoa('k'.repeat(32)))
  const cache = new EncryptedCache(createDbProvider(((f) => () => f)(new IDBFactory())), () => key)
  const repo = fakeRepo()
  const rede = { online: true }
  const deps: OfflineDeps = { repo, cache, userId: () => 'u1', online: () => rede.online }
  return { repo, cache, rede, deps }
}

const semRede = () => new ApiError('ERR_REDE', 0)
const conflito = () => new ApiError('ERR_CONFLITO_ESCALA', 409, { pessoa: 'Exemplo 10' })

describe('regras', () => {
  it('agrupa por ministério e separa a equipe', () => {
    const grupos = porMinisterio([item, { ...item, id: 'i2', ministerio: 'louvor' }, { ...item, ministerio: 'Som' }])
    expect(grupos.map((g) => [g.ministerio, g.itens.length])).toEqual([
      ['Louvor', 2],
      ['Som', 1],
    ])
    expect(separarCandidatos(candidatos)).toEqual({ equipe: [candidatos[0]], outros: [candidatos[1]] })
  })

  it('valida culto e item', () => {
    expect(Object.keys(validarCulto(cultoVazio()))).toEqual(['titulo', 'data_culto', 'horario_inicio', 'horario_fim'])
    expect(validarCulto({ ...culto, horario_fim: '19:00' })).toEqual({ horario_fim: 'errors.ERR_HORARIO_FIM_INVALIDO' })
    expect(validarCulto(culto)).toEqual({})
    expect(Object.keys(validarItem(itemVazio()))).toEqual(['ministerio', 'funcao', 'membro_id'])
    expect(validarItem({ ministerio: 'Som', funcao: 'Mesa', membro_id: 'a1' })).toEqual({})
  })

  it('o repositório usa os endpoints do módulo', async () => {
    const fetch = vi.fn<(url: RequestInfo | URL) => Promise<Response>>(
      async () => new Response(JSON.stringify({ items: [], total: 0 }), { status: 200 }),
    )
    const repo = createEscalasRepository(createApiClient({ fetch, devUserId: () => null }))
    await repo.listar('proximos')
    await repo.obter('c1')
    await repo.criarCulto(culto)
    await repo.atualizarCulto('c1', culto)
    await repo.excluirCulto('c1')
    await repo.escalar('c1', itemVazio())
    await repo.alterarItem('i1', {})
    await repo.substituir('i1', 'a2')
    await repo.remover('i1')
    await repo.candidatos('c1', 'Som')
    await repo.ministerios()
    await repo.vincular('Som e Mídia', 'membros', 'a1')
    await repo.desvincular('Som', 'lideres', 'a1')
    await repo.pacote()
    await repo.pessoas()
    const urls = fetch.mock.calls.map(([url]) => String(url))
    expect(urls).toHaveLength(15)
    expect(urls[11]).toContain('/ministerios/Som%20e%20M%C3%ADdia/membros/a1')
  })
})

describe('consulta com e sem rede', () => {
  it('usa o servidor e guarda o pacote cifrado', async () => {
    const { deps, cache, repo } = await ambiente()
    expect(await carregarEscalas(deps, 'proximos')).toEqual({ cultos: [culto], sincronizadoEm: null })
    expect(await cache.get('escalas.pacote:u1')).toEqual(pacote)
    repo.pacote.mockRejectedValueOnce(semRede())
    expect(await carregarEscalas(deps, 'proximos')).not.toBeNull()
  })

  it('sem rede usa o aparelho, por período', async () => {
    const { deps, rede, repo } = await ambiente()
    rede.online = false
    expect(await carregarEscalas(deps, 'proximos')).toBeNull()
    await prepararPacote(deps)
    expect(await carregarEscalas(deps, 'proximos')).toEqual({ cultos: [culto], sincronizadoEm: pacote.gerado_em })
    expect((await carregarEscalas(deps, 'anteriores'))?.cultos.map((c) => c.id)).toEqual(['c0', 'c-1'])
    expect(repo.listar).not.toHaveBeenCalled()
  })

  it('falha do servidor usa o aparelho, recusa não', async () => {
    const { deps, repo } = await ambiente()
    await prepararPacote(deps)
    repo.listar.mockRejectedValueOnce(semRede())
    expect((await carregarEscalas(deps, 'proximos'))?.sincronizadoEm).toBe(pacote.gerado_em)
    repo.listar.mockRejectedValueOnce(new ApiError('ERR_ACESSO_NEGADO', 403))
    await expect(carregarEscalas(deps, 'proximos')).rejects.toThrow()
  })
})

describe('useEscalasViewModel', () => {
  it('lista agrupado e libera as ações de quem pode', async () => {
    const { deps } = await ambiente()
    const vm = useEscalasViewModel({ deps, session: admin(), tr })
    await vm.carregar()
    expect(vm.grupos.value[0]!.ministerios[0]!.ministerio).toBe('Louvor')
    expect([vm.podeCriar.value, vm.podeEscalar.value, vm.podeVincular.value]).toEqual([true, true, true])
    expect(vm.carregando.value).toBe(false)
  })

  it('sem rede fica somente leitura e sem pacote avisa', async () => {
    const { deps, rede } = await ambiente()
    rede.online = false
    const vm = useEscalasViewModel({ deps, session: admin(), tr })
    await vm.carregar()
    expect([vm.semPacote.value, vm.somenteLeitura.value, vm.podeCriar.value]).toEqual([true, true, false])
    await prepararPacote(deps)
    await vm.mostrar('anteriores')
    expect(vm.periodo.value).toBe('anteriores')
    expect(vm.sincronizadoEm.value).toBe(pacote.gerado_em)
    expect(vm.podeEscalar.value).toBe(false)
  })

  it('mostra o erro do servidor', async () => {
    const { deps, repo } = await ambiente()
    repo.listar.mockRejectedValueOnce(new ApiError('ERR_ACESSO_NEGADO', 403))
    const vm = useEscalasViewModel({ deps, session: admin(), tr })
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_ACESSO_NEGADO')
  })
})

describe('useCultoFormViewModel', () => {
  it('cria depois de validar', async () => {
    const repo = fakeRepo()
    const aoConcluir = vi.fn()
    const vm = useCultoFormViewModel({ repo, tr, aoConcluir })
    await vm.carregar()
    expect(await vm.salvar()).toBe(false)
    expect(vm.erros.value.titulo).toBe('errors.ERR_CULTO_TITULO_INVALIDO')
    Object.assign(vm.form, { titulo: 'Vigília', data_culto: '2026-12-31', horario_inicio: '22:00', horario_fim: '23:59' })
    expect(await vm.salvar()).toBe(true)
    expect(aoConcluir).toHaveBeenCalledWith('novo')
  })

  it('edita e exclui, mostrando a recusa', async () => {
    const repo = fakeRepo()
    const aoConcluir = vi.fn()
    const vm = useCultoFormViewModel({ repo, tr, cultoId: 'c1', aoConcluir })
    await vm.carregar()
    expect(vm.form.titulo).toBe('Culto da Noite')
    expect(await vm.salvar()).toBe(true)
    expect(aoConcluir).toHaveBeenCalledWith('c1')
    repo.excluirCulto.mockRejectedValueOnce(new ApiError('ERR_CULTO_COM_ESCALA', 409))
    await vm.excluir()
    expect(vm.erro.value?.key).toBe('errors.ERR_CULTO_COM_ESCALA')
    await vm.excluir()
    expect(aoConcluir).toHaveBeenLastCalledWith()
  })
})

describe('useCultoViewModel', () => {
  async function montar(session = admin(), repo = fakeRepo()) {
    const vm = useCultoViewModel({ repo, session, tr, cultoId: 'c1' })
    await vm.carregar()
    return { vm, repo }
  }

  it('antes de carregar não há itens', () => {
    const vm = useCultoViewModel({ repo: fakeRepo(), session: admin(), tr, cultoId: 'c1' })
    expect(vm.grupos.value).toEqual([])
  })

  it('o líder de um ministério já vem escolhido e age só nele', async () => {
    const { vm, repo } = await montar(lider())
    expect(vm.form.ministerio).toBe('Louvor')
    expect(repo.candidatos).toHaveBeenCalledWith('c1', 'Louvor')
    expect([vm.gere('louvor'), vm.gere('Som'), vm.semMinisterio.value]).toEqual([true, false, false])
    const semNada = fakeRepo()
    semNada.ministerios.mockResolvedValueOnce([])
    expect((await montar(lider(), semNada)).vm.semMinisterio.value).toBe(true)
  })

  it('escala e mantém o ministério para o próximo', async () => {
    const { vm, repo } = await montar()
    expect(vm.gere('qualquer')).toBe(true)
    expect(vm.grupos.value).toHaveLength(1)
    expect(await vm.escalar()).toBe(false)
    await vm.escolherMinisterio('Louvor')
    expect(vm.opcoes.value.equipe).toHaveLength(1)
    Object.assign(vm.form, { funcao: 'Teclado', membro_id: 'a2' })
    expect(await vm.escalar()).toBe(true)
    expect(vm.form).toEqual({ ministerio: 'Louvor', funcao: '', membro_id: '' })
    Object.assign(vm.form, { funcao: 'Voz', membro_id: 'fora-da-lista' })
    repo.escalar.mockRejectedValueOnce(conflito())
    expect(await vm.escalar()).toBe(false)
    expect(vm.erro.value?.key).toBe('errors.ERR_CONFLITO_ESCALA')
    expect(vm.form.funcao).toBe('Voz')
  })

  it('confirma e desfaz', async () => {
    const { vm, repo } = await montar()
    await vm.confirmar(item)
    expect(repo.alterarItem).toHaveBeenLastCalledWith('i1', { confirmado: true })
    await vm.confirmar({ ...item, confirmado: true })
    expect(repo.alterarItem).toHaveBeenLastCalledWith('i1', { confirmado: false })
  })

  it('substitui, mantendo o diálogo quando há conflito', async () => {
    const { vm, repo } = await montar()
    await vm.substituir()
    await vm.abrirSubstituicao(item)
    expect(vm.opcoesSubstituto.value).toEqual({ equipe: [], outros: [candidatos[1]] })
    await vm.substituir()
    expect(repo.substituir).not.toHaveBeenCalled()
    vm.substituto.value = 'a2'
    repo.substituir.mockRejectedValueOnce(conflito())
    await vm.substituir()
    expect(vm.substituindo.value).not.toBeNull()
    await vm.substituir()
    expect(vm.substituindo.value).toBeNull()
  })

  it('remove somente depois de confirmar', async () => {
    const { vm, repo } = await montar()
    await vm.remover()
    expect(repo.remover).not.toHaveBeenCalled()
    vm.removendo.value = item
    await vm.remover()
    expect(repo.remover).toHaveBeenCalledWith('i1')
    expect(vm.removendo.value).toBeNull()
  })
})

describe('useMinisteriosViewModel', () => {
  it('vincula e remove pessoas', async () => {
    const repo = fakeRepo()
    const vm = useMinisteriosViewModel({ repo, tr })
    await vm.carregar()
    expect(vm.pessoas.value).toHaveLength(1)
    expect(await vm.adicionar()).toBe(false)
    expect(Object.keys(vm.erros.value)).toEqual(['ministerio', 'membro_id'])
    Object.assign(vm.form, { ministerio: ' Som ', membro_id: 'a2' })
    expect(await vm.adicionar()).toBe(true)
    expect(repo.vincular).toHaveBeenCalledWith('Som', 'membros', 'a2')
    expect(vm.form.membro_id).toBe('')
    await vm.remover('Louvor', 'membros', { membro_id: 'a1', nome: 'Exemplo 10' })
    expect(repo.desvincular).toHaveBeenCalledWith('Louvor', 'membros', 'a1')
  })
})

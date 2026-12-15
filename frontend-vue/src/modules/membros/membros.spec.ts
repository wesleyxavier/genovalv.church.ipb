import { flushPromises } from '@vue/test-utils'
import { nextTick } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { ApiError } from '@/shared/http/apiError'
import { createApiClient } from '@/shared/http/apiClient'
import { createSession, type Perfil } from '@/shared/session/session'
import { tr } from '@/testing/fakes'
import {
  createMembrosRepository,
  type FichaCompleta,
  type MembroBasico,
  type MembrosRepository,
} from './repository/membros.repository'
import {
  acoesDisponiveis,
  dadosDe,
  destinoDe,
  fichaCompleta,
  formatarCpf,
  formatarTelefone,
  formularioDe,
  formularioVazio,
  montarConsulta,
  NOVA_FAMILIA,
} from './use-cases/membros'
import { useConviteViewModel } from './viewmodels/useConvite.viewmodel'
import { useExportacaoViewModel } from './viewmodels/useExportacao.viewmodel'
import { useFamiliaViewModel } from './viewmodels/useFamilia.viewmodel'
import { useMembroFichaViewModel } from './viewmodels/useMembroFicha.viewmodel'
import { useMembroFormViewModel } from './viewmodels/useMembroForm.viewmodel'
import { useMembrosListViewModel } from './viewmodels/useMembrosList.viewmodel'

const basico: MembroBasico = {
  id: 'm2',
  nome_completo: 'Pessoa Exemplo',
  nome_exibicao: 'Exemplo',
  perfil: 'Membro',
  vinculo: 'MEMBRO',
  ativo: true,
}

const completa: FichaCompleta = {
  ...basico,
  cpf: '00000000191',
  telefone: '11900000000',
  email: 'pessoa@example.com',
  data_batismo: '2020-01-01',
  consentimento_lgpd_versao: '1.0',
  consentimento_lgpd_em: '2026-12-14T12:00:00Z',
  retencao_ate: null,
  anonimizado_em: null,
  created_at: '2026-12-14T12:00:00Z',
  data_nascimento: '1990-02-03',
  familia_id: null,
  familia: null,
  vinculos: { turmas: [], celulas: [], ministerios: [], familiares: [] },
}

function sessao(perfil: Perfil = 'Admin', id = 'm1') {
  const session = createSession()
  const gerencia = perfil === 'Admin' || perfil === 'Secretaria'
  session.ativar(
    {
      usuario: { id, nome_exibicao: 'Exemplo' },
      perfil,
      permissoes: [
        { acao: 'MembroExportarLgpd', escopo: gerencia ? 'Global' : 'Proprio' },
        ...(gerencia
          ? ['MembroEditar', 'ConviteCriar', 'FamiliaGerenciar'].map((acao) => ({ acao, escopo: 'Global' as const }))
          : []),
      ],
      expires_at: '',
      device_expires_at: '',
    },
    {} as CryptoKey,
  )
  return session
}

function fakeRepo() {
  return {
    listar: vi.fn(async () => ({ items: [basico], page: 1, page_size: 20, total: 1 })),
    obter: vi.fn<MembrosRepository['obter']>(async () => structuredClone(completa)),
    criar: vi.fn(async () => ({ id: 'novo' })),
    atualizar: vi.fn(async () => undefined),
    alterarSituacao: vi.fn(async () => undefined),
    exportar: vi.fn(async () => ({
      gerado_em: '2026-12-14T12:00:00Z',
      cadastro: completa,
      vinculos: completa.vinculos,
      presencas: [],
      contribuicoes: [],
    })),
    familias: vi.fn(async () => [{ id: 'f1', nome: 'Família Exemplo', total: 2 }]),
    definirFamilia: vi.fn<MembrosRepository['definirFamilia']>(async () => undefined),
    convidar: vi.fn(async () => ({ id: 'm2', link_simulado: '/ativar#token=abc' })),
  } satisfies MembrosRepository
}

const falha = (code: string, fields: ApiError['fields'] = []) => new ApiError(code, 422, {}, fields)

describe('repository', () => {
  it('monta os caminhos e usa Idempotency-Key nas mutações', async () => {
    const chamadas: [string, RequestInit][] = []
    const api = createApiClient({
      devUserId: () => null,
      fetch: (async (url: string, init: RequestInit) => {
        chamadas.push([url, init])
        return new Response('{}', { status: 200 })
      }) as typeof fetch,
    })
    const repo = createMembrosRepository(api)
    const dados = dadosDe(formularioVazio(), { novo: true, admin: false })
    await repo.listar({ q: 'a', page: 1 })
    await repo.obter('m2')
    await repo.criar(dados)
    await repo.atualizar('m2', dados)
    await repo.alterarSituacao('m2', 'inativacao')
    await repo.exportar('m2')

    expect(chamadas.map(([url, init]) => `${init.method} ${url}`)).toEqual([
      'GET /api/membros?q=a&page=1',
      'GET /api/membros/m2',
      'POST /api/membros',
      'PUT /api/membros/m2',
      'POST /api/membros/m2/inativacao',
      'GET /api/membros/m2/exportacao-lgpd',
    ])
    const comChave = chamadas.map(([, init]) => 'idempotency-key' in (init.headers as Record<string, string>))
    expect(comChave).toEqual([false, false, true, true, true, false])
  })
})

describe('use-cases', () => {
  it('monta a consulta sem filtros vazios', () => {
    expect(montarConsulta({ q: '  ', situacao: 'todos', vinculo: '' }, 2)).toEqual({
      q: undefined,
      situacao: undefined,
      vinculo: undefined,
      page: 2,
      page_size: 20,
    })
    expect(montarConsulta({ q: ' ana ', situacao: 'ativos', vinculo: 'VISITANTE' }, 1)).toMatchObject({
      q: 'ana',
      situacao: 'ativos',
      vinculo: 'VISITANTE',
    })
  })

  it('formata CPF e telefone', () => {
    expect(formatarCpf('00000000191')).toBe('000.000.001-91')
    expect(formatarCpf(null)).toBe('')
    expect(formatarTelefone('11900000000')).toBe('(11) 90000-0000')
    expect(formatarTelefone('1130000000')).toBe('(11) 3000-0000')
    expect(formatarTelefone(null)).toBe('')
  })

  it('decide as ações pela sessão e pelo alvo', () => {
    const tudo = { editar: true, inativar: true, reativar: false, anonimizar: true, exportar: true, convidar: true, familia: true }
    const nada = { editar: false, inativar: false, reativar: false, anonimizar: false, exportar: false, convidar: false, familia: false }
    expect(acoesDisponiveis(sessao(), completa)).toEqual(tudo)
    expect(acoesDisponiveis(sessao('Secretaria'), { ...completa, ativo: false })).toEqual({
      ...tudo,
      inativar: false,
      reativar: true,
      convidar: false,
    })
    expect(acoesDisponiveis(sessao('Admin', 'm2'), completa)).toEqual({
      ...tudo,
      inativar: false,
      anonimizar: false,
      convidar: false,
    })
    expect(acoesDisponiveis(sessao('Secretaria'), { ...completa, perfil: 'Admin' })).toEqual({
      ...nada,
      exportar: true,
      familia: true,
    })
    // Somente Admin convida quem tem acesso maior que o de Membro.
    expect(acoesDisponiveis(sessao('Secretaria'), { ...completa, perfil: 'Tesouraria' }).convidar).toBe(false)
    expect(acoesDisponiveis(sessao(), { ...completa, perfil: 'Tesouraria' }).convidar).toBe(true)
    expect(acoesDisponiveis(sessao(), { ...completa, email: null }).convidar).toBe(false)
    expect(acoesDisponiveis(sessao(), { ...completa, anonimizado_em: 'x' })).toEqual({ ...nada, exportar: true })
    expect(acoesDisponiveis(sessao('Membro'), basico)).toEqual(nada)
    expect(acoesDisponiveis(sessao('Membro', 'm2'), completa)).toEqual({ ...nada, exportar: true })
    expect(acoesDisponiveis(createSession(), basico)).toEqual(nada)
    expect(fichaCompleta(basico)).toBe(false)
  })

  it('converte o formulário em dados da API', () => {
    expect(formularioDe({ ...completa, email: null, data_batismo: null })).toMatchObject({
      cpf: '000.000.001-91',
      email: '',
      data_batismo: '',
    })
    const form = formularioDe(completa)
    expect(dadosDe(form, { novo: false, admin: true })).toMatchObject({
      perfil: 'Membro',
      email: 'pessoa@example.com',
    })
    expect(dadosDe(form, { novo: false, admin: false })).not.toHaveProperty('perfil')
    expect(dadosDe(form, { novo: false, admin: false })).not.toHaveProperty('consentimento_lgpd_versao')
    expect(dadosDe(form, { novo: true, admin: false }).consentimento_lgpd_versao).toBe('1.0')
    expect(dadosDe(formularioVazio(), { novo: true, admin: false })).toMatchObject({
      cpf: null,
      consentimento_lgpd_versao: null,
    })
  })
})

describe('lista', () => {
  it('carrega, busca da primeira página e informa o total', async () => {
    const repo = fakeRepo()
    const vm = useMembrosListViewModel({ repo, session: sessao(), tr })
    expect(vm.gerencia.value).toBe(true)
    expect(vm.proprioId.value).toBe('m1')
    await vm.carregar(3)
    expect(vm.itens.value).toEqual([basico])
    expect(vm.total.value).toBe(1)
    expect(vm.pagina.value).toBe(3)
    expect(vm.carregando.value).toBe(false)
    await vm.buscar()
    expect(vm.pagina.value).toBe(1)
    await vm.carregar()
    expect(repo.listar).toHaveBeenLastCalledWith(expect.objectContaining({ page: 1 }))
  })

  it('mostra o erro e ignora respostas atrasadas', async () => {
    const repo = fakeRepo()
    const vm = useMembrosListViewModel({ repo, session: createSession(), tr })
    expect(vm.proprioId.value).toBe('')
    repo.listar.mockRejectedValueOnce(falha('ERR_INTERNO'))
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_INTERNO')
    expect(vm.itens.value).toEqual([])

    for (const atrasada of [
      async () => ({ items: [], page: 1, page_size: 20, total: 99 }),
      async () => Promise.reject(falha('ERR_INTERNO')),
    ]) {
      repo.listar.mockImplementationOnce(atrasada)
      const primeira = vm.carregar(1)
      const segunda = vm.carregar(2)
      await Promise.all([primeira, segunda])
      expect(vm.total.value).toBe(1)
      expect(vm.erro.value).toBeNull()
    }
  })
})

describe('ficha', () => {
  it('carrega a ficha completa e a básica', async () => {
    const repo = fakeRepo()
    const vm = useMembroFichaViewModel({ repo, session: sessao(), tr, id: 'm2' })
    expect(vm.completa.value).toBeNull()
    expect(vm.acoes.value).toBeNull()
    await vm.carregar()
    expect(vm.completa.value?.cpf).toBe('00000000191')
    expect(vm.acoes.value?.editar).toBe(true)

    repo.obter.mockResolvedValueOnce(basico)
    await vm.carregar()
    expect(vm.completa.value).toBeNull()

    repo.obter.mockRejectedValueOnce(falha('ERR_NAO_ENCONTRADO'))
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_NAO_ENCONTRADO')
  })

  it('exige ciência para anonimizar e recarrega após a ação', async () => {
    const repo = fakeRepo()
    const vm = useMembroFichaViewModel({ repo, session: sessao(), tr, id: 'm2' })
    await vm.confirmar()
    vm.pendente.value = 'anonimizacao'
    await nextTick()
    expect(vm.podeConfirmar.value).toBe(false)
    await vm.confirmar()
    expect(repo.alterarSituacao).not.toHaveBeenCalled()

    vm.ciente.value = true
    const primeira = vm.confirmar()
    await vm.confirmar()
    await primeira
    expect(repo.alterarSituacao).toHaveBeenCalledExactlyOnceWith('m2', 'anonimizacao')
    expect(vm.pendente.value).toBeNull()
    expect(repo.obter).toHaveBeenCalledOnce()

    repo.alterarSituacao.mockRejectedValueOnce(falha('ERR_OPERACAO_PROTEGIDA'))
    vm.pendente.value = 'inativacao'
    await nextTick()
    expect(vm.ciente.value).toBe(false)
    await vm.confirmar()
    await flushPromises()
    expect(vm.pendente.value).toBeNull()
    expect(vm.erro.value?.key).toBe('errors.ERR_OPERACAO_PROTEGIDA')
    expect(vm.enviando.value).toBe(false)
  })
})

describe('formulário', () => {
  it('cadastra uma vez e navega para a ficha', async () => {
    const repo = fakeRepo()
    const aoSalvar = vi.fn()
    const vm = useMembroFormViewModel({ repo, session: sessao('Secretaria'), tr, aoSalvar })
    expect(vm.novo).toBe(true)
    expect(vm.admin.value).toBe(false)
    expect(vm.carregando.value).toBe(false)
    await vm.carregar()
    expect(repo.obter).not.toHaveBeenCalled()

    const primeiro = vm.salvar()
    await vm.salvar()
    await primeiro
    expect(repo.criar).toHaveBeenCalledOnce()
    expect(aoSalvar).toHaveBeenCalledWith('novo')
  })

  it('carrega para edição e atualiza', async () => {
    const repo = fakeRepo()
    const aoSalvar = vi.fn()
    const vm = useMembroFormViewModel({ repo, session: sessao(), tr, id: 'm2', aoSalvar })
    expect(vm.carregando.value).toBe(true)
    await vm.carregar()
    expect(vm.form.nome_completo).toBe('Pessoa Exemplo')
    await vm.salvar()
    expect(repo.atualizar).toHaveBeenCalledWith('m2', expect.objectContaining({ perfil: 'Membro' }))
    expect(aoSalvar).toHaveBeenCalledWith('m2')

    repo.obter.mockResolvedValueOnce(basico)
    const semDados = useMembroFormViewModel({ repo, session: sessao(), tr, id: 'm2', aoSalvar })
    await semDados.carregar()
    expect(semDados.form.nome_completo).toBe('')

    repo.obter.mockRejectedValueOnce(falha('ERR_NAO_ENCONTRADO'))
    await semDados.carregar()
    expect(semDados.erro.value?.key).toBe('errors.ERR_NAO_ENCONTRADO')
  })

  it('liga os erros aos campos', async () => {
    const repo = fakeRepo()
    const vm = useMembroFormViewModel({ repo, session: sessao(), tr, aoSalvar: vi.fn() })
    repo.criar.mockRejectedValueOnce(falha('ERR_VALIDACAO', [{ field: 'email', code: 'ERR_EMAIL_INVALIDO', params: {} }]))
    await vm.salvar()
    expect(vm.campos.value).toEqual({ email: 'errors.ERR_EMAIL_INVALIDO' })

    repo.criar.mockRejectedValueOnce(falha('ERR_CPF_DUPLICADO'))
    await vm.salvar()
    expect(vm.campos.value).toEqual({ cpf: 'errors.ERR_CPF_DUPLICADO' })

    repo.criar.mockRejectedValueOnce(falha('ERR_CONSENTIMENTO_OBRIGATORIO'))
    await vm.salvar()
    expect(vm.campos.value).toEqual({ consentimento: 'errors.ERR_CONSENTIMENTO_OBRIGATORIO' })

    repo.criar.mockRejectedValueOnce(new Error('rede'))
    await vm.salvar()
    expect(vm.campos.value).toEqual({})
    expect(vm.erro.value?.key).toBe('errors.generico')
    expect(vm.salvando.value).toBe(false)
  })
})

describe('exportação', () => {
  it('carrega os dados e imprime', async () => {
    const repo = fakeRepo()
    const imprimir = vi.fn()
    const vm = useExportacaoViewModel({ repo, tr, id: 'm2', imprimir })
    await vm.carregar()
    expect(vm.dados.value?.cadastro.id).toBe('m2')
    vm.imprimir()
    expect(imprimir).toHaveBeenCalledOnce()

    repo.exportar.mockRejectedValueOnce(falha('ERR_ACESSO_NEGADO'))
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_ACESSO_NEGADO')
  })
})

describe('família e convite', () => {
  it('traduz a escolha do formulário no destino', () => {
    expect(destinoDe('', 'x')).toEqual({ familia_id: null })
    expect(destinoDe('f1', 'x')).toEqual({ familia_id: 'f1' })
    expect(destinoDe(NOVA_FAMILIA, '  Família Exemplo ')).toEqual({ nova: 'Família Exemplo' })
    expect(formularioDe({ ...completa, data_nascimento: null }).data_nascimento).toBe('')
    expect(dadosDe(formularioDe(completa), { novo: false, admin: false }).data_nascimento).toBe('1990-02-03')
  })

  it('carrega as famílias, salva e avisa a ficha', async () => {
    const repo = fakeRepo()
    const aoSalvar = vi.fn()
    const vm = useFamiliaViewModel({ repo, tr, id: 'm2', aoSalvar })
    await vm.carregar('f1')
    expect(vm.familias.value).toHaveLength(1)
    expect(vm.escolha.value).toBe('f1')
    await vm.carregar(null)
    vm.escolha.value = NOVA_FAMILIA
    vm.nome.value = 'Família Nova'
    await vm.salvar()
    expect(repo.definirFamilia).toHaveBeenCalledWith('m2', { nova: 'Família Nova' })
    expect(aoSalvar).toHaveBeenCalledOnce()

    repo.definirFamilia.mockRejectedValueOnce(falha('ERR_FAMILIA_DUPLICADA'))
    await vm.salvar()
    expect(vm.erro.value?.key).toBe('errors.ERR_FAMILIA_DUPLICADA')
    expect(aoSalvar).toHaveBeenCalledOnce()
  })

  it('cria o convite e mostra o erro da recusa', async () => {
    const repo = fakeRepo()
    const vm = useConviteViewModel({ repo, tr, id: 'm2' })
    await vm.convidar()
    expect(vm.convite.value?.link_simulado).toBe('/ativar#token=abc')
    repo.convidar.mockRejectedValueOnce(falha('ERR_ACESSO_NEGADO'))
    await vm.convidar()
    expect(vm.convite.value).toBeNull()
    expect(vm.erro.value?.key).toBe('errors.ERR_ACESSO_NEGADO')
  })

  it('usa os caminhos de família e convite', async () => {
    const chamadas: string[] = []
    const api = createApiClient({
      devUserId: () => null,
      fetch: (async (url: string, init: RequestInit) => {
        chamadas.push(`${init.method} ${url}`)
        return new Response('{"items":[]}', { status: 200 })
      }) as typeof fetch,
    })
    const repo = createMembrosRepository(api)
    expect(await repo.familias()).toEqual([])
    await repo.definirFamilia('m2', { familia_id: null })
    await repo.convidar('m2')
    expect(chamadas).toEqual(['GET /api/familias', 'PUT /api/membros/m2/familia', 'POST /api/auth/convites'])
  })
})

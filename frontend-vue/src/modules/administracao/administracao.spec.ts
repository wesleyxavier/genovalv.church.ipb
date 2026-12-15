import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession } from '@/shared/session/session'
import { chave, sessaoDto, tr } from '@/testing/fakes'
import {
  type AdministracaoRepository,
  createAdministracaoRepository,
  type Usuario,
} from './repository/administracao.repository'
import { createSaudeRepository } from './repository/saude.repository'
import { rotuloDoMes, textoDaAcao, ultimosMeses, validarIgreja } from './use-cases/administracao'
import { useAuditoriaViewModel } from './viewmodels/useAuditoria.viewmodel'
import { useConfiguracoesViewModel } from './viewmodels/useConfiguracoes.viewmodel'
import { useRelatoriosViewModel } from './viewmodels/useRelatorios.viewmodel'
import { useUsuariosViewModel } from './viewmodels/useUsuarios.viewmodel'

const usuario: Usuario = {
  id: 'u2',
  nome: 'Pessoa Exemplo',
  email: null,
  perfil: 'Membro',
  bloqueado: false,
  sessoes: 1,
  convite_pendente: false,
}

const falha = () => new ApiError('ERR_OFFLINE', 0)

function fakeRepo() {
  return {
    usuarios: vi.fn<AdministracaoRepository['usuarios']>(async () => ({
      items: [usuario],
      page: 1,
      page_size: 20,
      total: 1,
    })),
    mudarPerfil: vi.fn<AdministracaoRepository['mudarPerfil']>(async () => undefined),
    bloquear: vi.fn<AdministracaoRepository['bloquear']>(async () => undefined),
    desbloquear: vi.fn<AdministracaoRepository['desbloquear']>(async () => undefined),
    revogar: vi.fn<AdministracaoRepository['revogar']>(async () => undefined),
    convidar: vi.fn<AdministracaoRepository['convidar']>(async () => ({ link_simulado: '/convite?token=x' })),
    historico: vi.fn<AdministracaoRepository['historico']>(async () => ({
      items: [],
      page: 1,
      page_size: 20,
      total: 0,
    })),
    autores: vi.fn<AdministracaoRepository['autores']>(async () => [{ id: 'u1', nome: 'Pessoa Exemplo' }]),
    relatorio: vi.fn<AdministracaoRepository['relatorio']>(async (mes) => ({
      mes,
      membros: { total: 0, vinculos: [] },
      eventos: [],
      contribuicoes: null,
    })),
    igreja: vi.fn<AdministracaoRepository['igreja']>(async () => ({ nome: 'Igreja Exemplo', endereco: null })),
    gravarIgreja: vi.fn<AdministracaoRepository['gravarIgreja']>(async () => undefined),
  } satisfies AdministracaoRepository
}

function sessao(...acoes: string[]) {
  const session = createSession()
  session.ativar({ ...sessaoDto, permissoes: acoes.map((acao) => ({ acao, escopo: 'Global' as const })) }, chave)
  return session
}

describe('administração: contrato e regras', () => {
  it('usa os caminhos do contrato', async () => {
    const chamadas: string[] = []
    const api = createApiClient({
      devUserId: () => null,
      fetch: (async (url: string, init: RequestInit) => {
        chamadas.push(`${init.method} ${url}`)
        return new Response('{"items":[],"status":"ok"}', { status: 200 })
      }) as typeof fetch,
    })
    const repo = createAdministracaoRepository(api)
    await repo.usuarios({ q: '', page: 1 })
    await repo.mudarPerfil('a b', 'Admin')
    await repo.bloquear('u2')
    await repo.desbloquear('u2')
    await repo.revogar('u2')
    await repo.convidar('u2')
    await repo.historico({ dias: '7' })
    expect(await repo.autores()).toEqual([])
    await repo.relatorio('2026-12')
    await repo.igreja()
    await repo.gravarIgreja({ nome: 'Igreja', endereco: null })
    await createSaudeRepository(api).health()
    expect(chamadas).toEqual([
      'GET /api/usuarios?page=1',
      'PUT /api/usuarios/a%20b/perfil',
      'POST /api/usuarios/u2/bloqueio',
      'POST /api/usuarios/u2/desbloqueio',
      'POST /api/usuarios/u2/revogacao',
      'POST /api/auth/convites',
      'GET /api/auditoria?dias=7',
      'GET /api/auditoria/usuarios',
      'GET /api/relatorios?mes=2026-12',
      'GET /api/configuracoes',
      'PUT /api/configuracoes',
      'GET /api/health',
    ])
  })

  it('monta meses, traduz ações e valida a igreja', () => {
    expect(ultimosMeses('2026-02-10', 3)).toEqual(['2026-02', '2026-01', '2025-12'])
    expect(ultimosMeses('2026-12-14')).toHaveLength(12)
    expect(rotuloDoMes('2026-12')).toBe('Dezembro/2026')
    expect(
      textoDaAcao(
        'acesso.entrar',
        (c) => `T:${c}`,
        () => true,
      ),
    ).toBe('T:administracao.acoes.acesso.entrar')
    expect(
      textoDaAcao(
        'outra.acao',
        (c) => c,
        () => false,
      ),
    ).toBe('outra.acao')
    expect(validarIgreja({ nome: ' a ' })).toEqual({ nome: 'errors.ERR_IGREJA_NOME_INVALIDO' })
    expect(validarIgreja({ nome: 'x'.repeat(121) })).toHaveProperty('nome')
    expect(validarIgreja({ nome: 'Igreja' })).toEqual({})
  })
})

describe('useUsuariosViewModel', () => {
  it('lista, filtra e limpa a lista quando falha', async () => {
    const repo = fakeRepo()
    const vm = useUsuariosViewModel({ repo, session: createSession(), tr })
    vm.filtro.q = ' ana '
    await vm.buscar()
    expect(repo.usuarios).toHaveBeenCalledWith({ q: 'ana', perfil: '', page: 1 })
    expect(vm.total.value).toBe(1)
    repo.usuarios.mockRejectedValueOnce(falha())
    await vm.carregar(2)
    expect(vm.itens.value).toEqual([])
    expect(vm.total.value).toBe(0)
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
  })

  it('aplica cada ação sobre o usuário selecionado', async () => {
    const repo = fakeRepo()
    const vm = useUsuariosViewModel({ repo, session: sessao(), tr })
    // Sem seleção, nada acontece.
    await vm.salvarPerfil()
    await vm.convidar()
    expect(repo.mudarPerfil).not.toHaveBeenCalled()
    expect(repo.convidar).not.toHaveBeenCalled()
    expect(vm.proprio('u1')).toBe(true)
    expect(vm.proprio('u2')).toBe(false)

    vm.abrir(usuario)
    vm.perfilEscolhido.value = 'Secretaria'
    await vm.salvarPerfil()
    expect(repo.mudarPerfil).toHaveBeenCalledWith('u2', 'Secretaria')
    expect(vm.selecionado.value).toBeNull()

    for (const [acao, chamada] of [
      [vm.bloquear, repo.bloquear],
      [vm.desbloquear, repo.desbloquear],
      [vm.revogar, repo.revogar],
    ] as const) {
      vm.abrir(usuario)
      await acao()
      expect(chamada).toHaveBeenCalledWith('u2')
    }

    vm.abrir(usuario)
    await vm.convidar()
    expect(vm.convite.value?.link_simulado).toBe('/convite?token=x')
    expect(vm.selecionado.value).not.toBeNull()
    vm.fechar()
    expect(vm.selecionado.value).toBeNull()
  })

  it('mantém o diálogo aberto quando a ação falha', async () => {
    const repo = fakeRepo()
    repo.bloquear.mockRejectedValueOnce(falha())
    repo.convidar.mockRejectedValueOnce(falha())
    const vm = useUsuariosViewModel({ repo, session: createSession(), tr })
    vm.abrir(usuario)
    await vm.bloquear()
    expect(vm.selecionado.value).not.toBeNull()
    expect(vm.erroDaAcao.value?.key).toBe('errors.ERR_OFFLINE')
    await vm.convidar()
    expect(vm.convite.value).toBeNull()
    expect(repo.usuarios).not.toHaveBeenCalled()
  })
})

describe('useAuditoriaViewModel', () => {
  it('carrega autores e histórico com os filtros', async () => {
    const repo = fakeRepo()
    const vm = useAuditoriaViewModel({ repo, tr })
    await vm.iniciar()
    expect(vm.autores.value).toHaveLength(1)
    expect(repo.historico).toHaveBeenCalledWith({ usuario: '', dias: '30', page: 1 })
    expect(vm.carregando.value).toBe(false)
  })

  it('segue sem autores e limpa o histórico quando falha', async () => {
    const repo = fakeRepo()
    repo.autores.mockRejectedValueOnce(falha())
    repo.historico.mockRejectedValueOnce(falha())
    const vm = useAuditoriaViewModel({ repo, tr })
    await vm.iniciar()
    expect(vm.autores.value).toEqual([])
    expect(vm.total.value).toBe(0)
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
  })
})

describe('useRelatoriosViewModel', () => {
  it('começa no mês atual e troca de mês', async () => {
    const repo = fakeRepo()
    const vm = useRelatoriosViewModel({ repo, tr, hoje: '2026-12-14' })
    expect(vm.mes.value).toBe('2026-12')
    expect(vm.meses).toHaveLength(12)
    await vm.carregar()
    expect(vm.dados.value?.mes).toBe('2026-12')
    repo.relatorio.mockRejectedValueOnce(falha())
    vm.mes.value = '2026-11'
    await vm.carregar()
    expect(vm.dados.value).toBeNull()
    expect(vm.carregando.value).toBe(false)
  })
})

describe('useConfiguracoesViewModel', () => {
  const saude = { health: vi.fn(async () => ({ status: 'ok' })) }

  it('carrega, valida e grava os dados da igreja', async () => {
    const repo = fakeRepo()
    const vm = useConfiguracoesViewModel({ repo, saude, session: sessao('ConfiguracaoGerenciar'), tr })
    expect(vm.podeEditar.value).toBe(true)
    await vm.carregar()
    expect(vm.form).toEqual({ nome: 'Igreja Exemplo', endereco: '' })
    await vm.salvar()
    expect(repo.gravarIgreja).toHaveBeenCalledWith({ nome: 'Igreja Exemplo', endereco: null })
    vm.form.endereco = ' Rua Exemplo '
    await vm.salvar()
    expect(repo.gravarIgreja).toHaveBeenLastCalledWith({ nome: 'Igreja Exemplo', endereco: 'Rua Exemplo' })
    vm.form.nome = ''
    await vm.salvar()
    expect(repo.gravarIgreja).toHaveBeenCalledTimes(2)
    expect(vm.erros.value.nome).toBe('errors.ERR_IGREJA_NOME_INVALIDO')
  })

  it('mostra a sessão e a situação do sistema', async () => {
    const repo = fakeRepo()
    repo.igreja.mockResolvedValueOnce({ nome: '', endereco: 'Rua Exemplo' })
    const vm = useConfiguracoesViewModel({ repo, saude, session: sessao(), tr })
    expect(vm.podeEditar.value).toBe(false)
    expect(vm.perfil.value).toBe('Admin')
    expect(vm.sessaoAte.value).toContain('09:30')
    expect(vm.aparelhoAte.value).toContain('21/12')
    await vm.carregar()
    expect(vm.form.endereco).toBe('Rua Exemplo')
    await vm.verificar()
    expect(vm.sistema.value).toBe('ok')
  })

  it.each([[() => Promise.resolve({ status: 'outro' })], [() => Promise.reject(new Error('503'))]])(
    'informa falha do servidor (%#)',
    async (health) => {
      const vm = useConfiguracoesViewModel({ repo: fakeRepo(), saude: { health }, session: createSession(), tr })
      await vm.verificar()
      expect(vm.sistema.value).toBe('falha')
    },
  )
})

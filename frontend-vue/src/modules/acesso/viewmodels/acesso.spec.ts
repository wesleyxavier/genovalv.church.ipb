import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useAnnouncer } from '@/shared/composables/useAnnouncer'
import { ApiError } from '@/shared/http/apiError'
import { fakeDeps, tr } from '@/testing/fakes'
import { useAcessoViewModel } from './useAcesso.viewmodel'
import { useBloqueioViewModel } from './useBloqueio.viewmodel'
import { useLogoutViewModel } from './useLogout.viewmodel'

const { polite, assertive } = useAnnouncer()
const anunciar = () => vi.advanceTimersByTime(100)

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

describe('useAcessoViewModel', () => {
  function criar(deps = fakeDeps(null), destino: unknown = '/membros') {
    const navegar = vi.fn()
    return { deps, navegar, vm: useAcessoViewModel({ deps, tr, navegar, destino }) }
  }

  it('carrega os usuários', async () => {
    const { vm } = criar()
    expect(vm.carregando.value).toBe(true)
    await vm.carregar()
    expect(vm.usuarios.value).toHaveLength(2)
    expect(vm.carregando.value).toBe(false)
    expect(vm.erro.value).toBeNull()
  })

  it('anuncia o erro ao listar', async () => {
    const { vm, deps } = criar()
    deps.repo.usuariosDev.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.carregar()
    anunciar()
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
    expect(assertive.value).toContain('errors.ERR_OFFLINE')
  })

  it('entra, anuncia e navega para o destino', async () => {
    const { vm, navegar } = criar()
    await vm.entrar({ id: 'u2', nome_exibicao: 'Exemplo 2', perfil: 'Secretaria' })
    anunciar()
    expect(navegar).toHaveBeenCalledWith('/membros')
    expect(polite.value).toContain('Exemplo 2')
    expect(vm.entrando.value).toBeNull()
  })

  it('ignora um segundo toque enquanto entra', async () => {
    const { vm, deps } = criar()
    const usuario = { id: 'u2', nome_exibicao: 'Exemplo 2', perfil: 'Secretaria' as const }
    await Promise.all([vm.entrar(usuario), vm.entrar(usuario)])
    expect(deps.repo.me).toHaveBeenCalledOnce()
  })

  it('mostra falha quando a sessão não abre', async () => {
    const { vm, deps, navegar } = criar()
    deps.repo.me.mockRejectedValueOnce(new ApiError('ERR_INTERNO', 500))
    await vm.entrar({ id: 'u2', nome_exibicao: 'Exemplo 2', perfil: 'Secretaria' })
    expect(vm.erro.value?.key).toBe('acesso.falha')
    expect(navegar).not.toHaveBeenCalled()
  })
})

describe('useLogoutViewModel', () => {
  function criar() {
    const deps = fakeDeps()
    const aoSair = vi.fn()
    return { deps, aoSair, vm: useLogoutViewModel({ deps, tr, aoSair }) }
  }

  it('sai e navega', async () => {
    const { vm, aoSair } = criar()
    await vm.sair()
    anunciar()
    expect(aoSair).toHaveBeenCalled()
    expect(vm.pendentes.value).toBeNull()
    expect(polite.value).toBe('acesso.saiu')
  })

  it('bloqueia com pendências, anuncia e permite fechar', async () => {
    const { vm, deps, aoSair } = criar()
    deps.outbox.count.mockResolvedValue(2)
    await vm.sair()
    anunciar()
    expect(vm.pendentes.value).toBe(2)
    expect(assertive.value).toContain('acesso.bloqueio.descricao')
    expect(aoSair).not.toHaveBeenCalled()
    vm.fechar()
    expect(vm.pendentes.value).toBeNull()
  })

  it('anuncia a falha do servidor e libera o botão', async () => {
    const { vm, deps, aoSair } = criar()
    deps.repo.logout.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.sair()
    anunciar()
    expect(assertive.value).toContain('errors.ERR_OFFLINE')
    expect(vm.saindo.value).toBe(false)
    expect(aoSair).not.toHaveBeenCalled()
  })

  it('ignora um segundo toque enquanto sai', async () => {
    const { vm, deps } = criar()
    await Promise.all([vm.sair(), vm.sair()])
    expect(deps.repo.logout).toHaveBeenCalledOnce()
  })
})

describe('useBloqueioViewModel', () => {
  it('libera quando a sessão volta', async () => {
    const aoLiberar = vi.fn()
    const vm = useBloqueioViewModel(fakeDeps(), tr, aoLiberar)
    await Promise.all([vm.reconectar(), vm.reconectar()])
    anunciar()
    expect(aoLiberar).toHaveBeenCalledOnce()
    expect(polite.value).toBe('acesso.bloqueado.reconectado')
    expect(vm.reconectando.value).toBe(false)
  })

  it('libera também quando a sessão pede novo acesso', async () => {
    const aoLiberar = vi.fn()
    await useBloqueioViewModel(fakeDeps(null), tr, aoLiberar).reconectar()
    expect(aoLiberar).toHaveBeenCalled()
  })

  it('continua bloqueada sem conexão', async () => {
    const deps = fakeDeps()
    deps.repo.me.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    const aoLiberar = vi.fn()
    await useBloqueioViewModel(deps, tr, aoLiberar).reconectar()
    anunciar()
    expect(aoLiberar).not.toHaveBeenCalled()
    expect(assertive.value).toBe('acesso.bloqueado.semConexao')
  })
})

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useAnnouncer } from '@/shared/composables/useAnnouncer'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { fakeDeps, tr } from '@/testing/fakes'
import { createAuthRepository } from '../repository/auth.repository'
import { ativarConta, tokenDoEndereco } from '../use-cases/ativar'
import { useAcessoViewModel } from './useAcesso.viewmodel'
import { useAtivacaoViewModel } from './useAtivacao.viewmodel'
import { useLinkViewModel } from './useLink.viewmodel'

const { polite, assertive } = useAnnouncer()
const anunciar = () => vi.advanceTimersByTime(100)

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

function memoria(inicial: string | null = null) {
  let valor = inicial
  return {
    get: () => valor,
    set: (novo: string) => void (valor = novo),
    clear: () => void (valor = null),
  }
}

describe('rotas de acesso', () => {
  it('usa os caminhos do contrato', async () => {
    const chamadas: string[] = []
    const api = createApiClient({
      devUserId: () => null,
      fetch: (async (url: string, init: RequestInit) => {
        chamadas.push(`${init.method} ${url} ${String(init.body)}`)
        return new Response('{"usuario_id":"u1"}', { status: 200 })
      }) as typeof fetch,
    })
    const repo = createAuthRepository(api)
    await repo.solicitarLink('a@example.com')
    await repo.aceitarConvite('abc')
    await repo.encerrarSessoes()
    expect(chamadas).toEqual([
      'POST /api/auth/link {"email":"a@example.com"}',
      'POST /api/auth/convites/aceitar {"token":"abc"}',
      'POST /api/auth/sessoes/encerrar {}',
    ])
  })
})

describe('useLinkViewModel', () => {
  it('pede o link e mostra a confirmação neutra', async () => {
    const { repo } = fakeDeps()
    const vm = useLinkViewModel({ repo, tr })
    vm.email.value = '  pessoa@example.com '
    await vm.enviar()
    anunciar()
    expect(repo.solicitarLink).toHaveBeenCalledWith('pessoa@example.com')
    expect(vm.enviado.value).toBe(true)
    expect(polite.value).toContain('acesso.linkEnviado')
  })

  it('exige o e-mail e mostra a falha do servidor', async () => {
    const { repo } = fakeDeps()
    const vm = useLinkViewModel({ repo, tr })
    await vm.enviar()
    expect(vm.erros.value.email).toBe('errors.ERR_EMAIL_INVALIDO')
    expect(repo.solicitarLink).not.toHaveBeenCalled()

    repo.solicitarLink.mockRejectedValueOnce(new ApiError('ERR_FUNCIONALIDADE_DESABILITADA', 501))
    vm.email.value = 'x@example.com'
    await vm.enviar()
    expect(vm.erro.value?.key).toBe('errors.ERR_FUNCIONALIDADE_DESABILITADA')
    expect(vm.enviado.value).toBe(false)
  })

  it('lembra o e-mail somente quando a pessoa marca', async () => {
    const { repo } = fakeDeps()
    const lembranca = memoria('salvo@example.com')
    const vm = useLinkViewModel({ repo, tr, lembranca })
    expect([vm.email.value, vm.lembrar.value]).toEqual(['salvo@example.com', true])
    await vm.enviar()
    expect(lembranca.get()).toBe('salvo@example.com')
    vm.lembrar.value = false
    await vm.enviar()
    expect(lembranca.get()).toBeNull()

    const novo = useLinkViewModel({ repo, tr, lembranca })
    expect([novo.email.value, novo.lembrar.value]).toEqual(['', false])
  })
})

describe('ativação', () => {
  it('lê o token somente do fragmento', () => {
    expect(tokenDoEndereco('#token=a_b-c')).toBe('a_b-c')
    expect(tokenDoEndereco('')).toBe('')
    expect(tokenDoEndereco('#outro=1')).toBe('')
  })

  it('aceita o convite, limpa o cache anterior e abre a sessão', async () => {
    const deps = fakeDeps(null)
    expect(await ativarConta(deps, 'abc')).toEqual({ entrou: true })
    expect(deps.repo.aceitarConvite).toHaveBeenCalledWith('abc')
    expect(deps.cache.clear).toHaveBeenCalled()
    expect(deps.devUser.get()).toBe('u2')
    expect(deps.session.status).toBe('ativa')
  })

  it('não troca de pessoa com envios pendentes', async () => {
    const deps = fakeDeps()
    deps.outbox.count.mockResolvedValue(2)
    const aoEntrar = vi.fn()
    const vm = useAtivacaoViewModel({ deps, tr, token: 'abc', aoEntrar })
    await vm.ativar()
    anunciar()
    expect(vm.pendentes.value).toBe(2)
    expect(assertive.value).toContain('acesso.ativar.pendentes')
    expect(deps.repo.aceitarConvite).not.toHaveBeenCalled()
    expect(aoEntrar).not.toHaveBeenCalled()
  })

  it('entra e segue para o início', async () => {
    const aoEntrar = vi.fn()
    const vm = useAtivacaoViewModel({ deps: fakeDeps(null), tr, token: 'abc', aoEntrar })
    await vm.ativar()
    expect(aoEntrar).toHaveBeenCalledOnce()
  })

  it('mostra o convite inválido e ignora a tela sem token', async () => {
    const deps = fakeDeps(null)
    deps.repo.aceitarConvite.mockRejectedValueOnce(new ApiError('ERR_CONVITE_INVALIDO', 422))
    const vm = useAtivacaoViewModel({ deps, tr, token: 'abc', aoEntrar: vi.fn() })
    await vm.ativar()
    expect(vm.erro.value?.key).toBe('errors.ERR_CONVITE_INVALIDO')

    const semToken = useAtivacaoViewModel({ deps, tr, token: '', aoEntrar: vi.fn() })
    await semToken.ativar()
    expect(deps.repo.aceitarConvite).toHaveBeenCalledOnce()
  })
})

describe('acesso fora do desenvolvimento', () => {
  it('esconde os usuários fictícios sem mostrar erro', async () => {
    const deps = fakeDeps(null)
    deps.repo.usuariosDev.mockRejectedValueOnce(new ApiError('ERR_NAO_ENCONTRADO', 404))
    const vm = useAcessoViewModel({ deps, tr, navegar: vi.fn(), destino: undefined })
    await vm.carregar()
    expect(vm.modoDev.value).toBe(false)
    expect(vm.erro.value).toBeNull()
  })
})

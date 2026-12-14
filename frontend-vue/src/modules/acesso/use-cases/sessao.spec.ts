import { describe, expect, it, vi } from 'vitest'
import { ApiError } from '@/shared/http/apiError'
import { createSession } from '@/shared/session/session'
import { chave, fakeDeps, sessaoDto } from '@/testing/fakes'
import { carregarSessao } from './carregar-sessao'
import { entrarComoUsuarioDev, listarUsuariosDev } from './entrar'
import { protegerRota } from './proteger-rota'
import { sair } from './sair'

describe('carregarSessao', () => {
  it('fica anônima sem usuário escolhido e não chama a API', async () => {
    const deps = fakeDeps(null)
    expect(await carregarSessao(deps)).toBe('anonima')
    expect(deps.repo.me).not.toHaveBeenCalled()
  })

  it('ativa a sessão e guarda somente a CryptoKey', async () => {
    const deps = fakeDeps()
    expect(await carregarSessao(deps)).toBe('ativa')
    expect(deps.importKey).toHaveBeenCalledWith(sessaoDto.indexeddb_key_b64)
    expect(deps.session.key).toStrictEqual(chave)
    expect(JSON.stringify(deps.session)).not.toContain(sessaoDto.indexeddb_key_b64)
    expect(deps.session.escopo('MembroListar')).toBe('Global')
    expect(deps.session.escopo('Outra')).toBeNull()
    expect(deps.session.pode()).toBe(true)
  })

  it.each([
    [new ApiError('ERR_NAO_AUTENTICADO', 401), 'anonima', null],
    [new ApiError('ERR_OFFLINE', 0), 'offline', 'u1'],
    [new ApiError('ERR_BANCO_INDISPONIVEL', 503), 'indisponivel', 'u1'],
    [new Error('chave'), 'indisponivel', 'u1'],
  ])('trata a falha %s como %s', async (erro, status, usuario) => {
    const deps = fakeDeps()
    deps.repo.me.mockRejectedValueOnce(erro)
    expect(await carregarSessao(deps)).toBe(status)
    expect(deps.devUser.get()).toBe(usuario)
  })
})

describe('entrar', () => {
  it('lista os usuários em ordem numérica', async () => {
    const usuarios = await listarUsuariosDev(fakeDeps())
    expect(usuarios.map((u) => u.id)).toEqual(['u2', 'u10'])
  })

  it('abre a sessão do usuário escolhido', async () => {
    const deps = fakeDeps(null)
    expect(await entrarComoUsuarioDev(deps, 'u2')).toBe(true)
    expect(deps.devUser.get()).toBe('u2')
  })

  it('desfaz a escolha quando a sessão não abre', async () => {
    const deps = fakeDeps(null)
    deps.repo.me.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    expect(await entrarComoUsuarioDev(deps, 'u2')).toBe(false)
    expect(deps.devUser.get()).toBeNull()
    expect(deps.session.status).toBe('anonima')
  })
})

describe('sair', () => {
  it('apaga sessão, cache e usuário quando não há pendências', async () => {
    const deps = fakeDeps()
    await carregarSessao(deps)
    expect(await sair(deps)).toEqual({ saiu: true })
    expect(deps.repo.logout).toHaveBeenCalled()
    expect(deps.cache.clear).toHaveBeenCalled()
    expect(deps.devUser.get()).toBeNull()
    expect(deps.session.key).toBeNull()
    expect(deps.outbox.flush).not.toHaveBeenCalled()
  })

  it('sincroniza antes de sair', async () => {
    const deps = fakeDeps()
    deps.outbox.count.mockResolvedValueOnce(2).mockResolvedValueOnce(0)
    expect(await sair(deps)).toEqual({ saiu: true })
    expect(deps.outbox.flush).toHaveBeenCalledWith(deps.sender)
  })

  it('bloqueia quando a sincronização não esvazia a fila', async () => {
    const deps = fakeDeps()
    deps.outbox.count.mockResolvedValue(1)
    expect(await sair(deps)).toEqual({ saiu: false, pendentes: 1 })
    expect(deps.repo.logout).not.toHaveBeenCalled()
  })

  it('bloqueia offline sem tentar enviar', async () => {
    const deps = fakeDeps()
    deps.outbox.count.mockResolvedValue(3)
    deps.online.mockReturnValue(false)
    expect(await sair(deps)).toEqual({ saiu: false, pendentes: 3 })
    expect(deps.outbox.flush).not.toHaveBeenCalled()
  })
})

describe('protegerRota', () => {
  const rota = (meta: object = {}, name = 'x', fullPath = '/x') => ({ name, fullPath, meta: { titleKey: 't', ...meta } })

  function sessao(status: 'ativa' | 'anonima' | 'offline') {
    const session = createSession()
    if (status === 'ativa') session.ativar(sessaoDto, chave)
    else session.encerrar(status)
    return session
  }

  it('carrega a sessão na primeira navegação', async () => {
    const session = createSession()
    const carregar = vi.fn(async () => session.ativar(sessaoDto, chave))
    expect(await protegerRota(rota(), session, carregar)).toBe(true)
    expect(carregar).toHaveBeenCalledOnce()
  })

  it('manda o anônimo para o acesso com o destino', async () => {
    const carregar = vi.fn()
    expect(await protegerRota(rota(), sessao('anonima'), carregar)).toEqual({
      name: 'acesso',
      query: { destino: '/x' },
    })
    expect(await protegerRota(rota({}, 'inicio', '/'), sessao('anonima'), carregar)).toEqual({
      name: 'acesso',
      query: {},
    })
    expect(carregar).not.toHaveBeenCalled()
  })

  it('não mostra o acesso a quem já entrou', async () => {
    const publico = rota({ public: true }, 'acesso', '/acesso')
    expect(await protegerRota(publico, sessao('ativa'), vi.fn())).toEqual({ path: '/' })
    expect(await protegerRota(publico, sessao('anonima'), vi.fn())).toBe(true)
  })

  it('aplica a permissão da rota', async () => {
    const session = sessao('ativa')
    expect(await protegerRota(rota({ acao: 'MembroListar' }), session, vi.fn())).toBe(true)
    expect(await protegerRota(rota({ acao: 'EbdConsultar' }), session, vi.fn())).toEqual({ name: 'acesso-negado' })
  })

  it('deixa a tela de bloqueio aparecer quando offline', async () => {
    expect(await protegerRota(rota({ acao: 'EbdConsultar' }), sessao('offline'), vi.fn())).toBe(true)
  })
})

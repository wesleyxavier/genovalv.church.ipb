import { describe, expect, it, vi } from 'vitest'
import { createSession } from '@/shared/session/session'
import type { MenuItem } from '@/shared/types/module'
import { chave, sessaoDto } from '@/testing/fakes'
import { useInicioViewModel } from './useInicio.viewmodel'

const menu: MenuItem[] = [
  { to: '/', labelKey: 'inicio.menu', icon: 'home', order: 0 },
  { to: '/membros', labelKey: 'membros.menu', icon: 'users', order: 20, acao: 'MembroListar' },
  { to: '/proprio', labelKey: 'x', icon: 'user', order: 25, acao: 'MembroListar', ocultaNoEscopo: 'Global' },
  { to: '/ebd', labelKey: 'ebd.menu', icon: 'book', order: 30, acao: 'EbdConsultar' },
]

describe('useInicioViewModel', () => {
  it('mostra somente dados da sessão e atalhos permitidos', () => {
    const session = createSession()
    const saude = { health: vi.fn() }
    expect(useInicioViewModel({ session, menu, saude }).nome.value).toBe('')
    expect(useInicioViewModel({ session, menu, saude }).perfil.value).toBeNull()
    expect(useInicioViewModel({ session, menu, saude }).sessaoAte.value).toBe('')
    session.ativar(sessaoDto, chave)
    const vm = useInicioViewModel({ session, menu, saude })
    expect(vm.nome.value).toBe('Exemplo 1')
    expect(vm.atalhos.value.map((a) => a.to)).toEqual(['/membros'])
    expect(vm.sessaoAte.value).toContain('09:30')
    expect(vm.aparelhoAte.value).toContain('21/12')
  })

  it.each([
    [() => Promise.resolve({ status: 'ok' }), 'ok'],
    [() => Promise.resolve({ status: 'outro' }), 'falha'],
    [() => Promise.reject(new Error('503')), 'falha'],
  ])('verifica o sistema (%#)', async (health, esperado) => {
    const vm = useInicioViewModel({ session: createSession(), menu, saude: { health } })
    expect(vm.sistema.value).toBe('verificando')
    await vm.verificar()
    expect(vm.sistema.value).toBe(esperado)
  })
})

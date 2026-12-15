import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { tr } from '@/testing/fakes'
import { createPerfilRepository, type MeuPerfil, type PerfilRepository } from './repository/perfil.repository'
import { dadosDe, formularioDe } from './use-cases/perfil'
import { useEditarPerfilViewModel } from './viewmodels/useEditarPerfil.viewmodel'
import { usePerfilViewModel } from './viewmodels/usePerfil.viewmodel'

const perfil: MeuPerfil = {
  id: 'm1',
  nome_completo: 'Pessoa Exemplo',
  nome_exibicao: 'Exemplo',
  perfil: 'Membro',
  email: 'pessoa@example.com',
  telefone: '11900000000',
  data_nascimento: '1985-01-12',
  membro_desde: '2026-12-14T12:00:00Z',
  familia: 'Família Exemplo',
  familiares: ['Pessoa Parente'],
}

function fakeRepo() {
  return {
    obter: vi.fn(async () => structuredClone(perfil)),
    atualizar: vi.fn<PerfilRepository['atualizar']>(async () => undefined),
  } satisfies PerfilRepository
}

describe('perfil', () => {
  it('usa os caminhos do contrato', async () => {
    const chamadas: string[] = []
    const api = createApiClient({
      devUserId: () => null,
      fetch: (async (url: string, init: RequestInit) => {
        chamadas.push(`${init.method} ${url}`)
        return new Response('{}', { status: 200 })
      }) as typeof fetch,
    })
    const repo = createPerfilRepository(api)
    await repo.obter()
    await repo.atualizar({ nome_completo: 'x', telefone: null, data_nascimento: null })
    expect(chamadas).toEqual(['GET /api/perfil', 'PUT /api/perfil'])
  })

  it('envia somente os três campos editáveis', () => {
    const form = formularioDe({ ...perfil, data_nascimento: null }, '')
    expect(form.data_nascimento).toBe('')
    expect(dadosDe(form)).toEqual({ nome_completo: 'Pessoa Exemplo', telefone: null, data_nascimento: null })
    expect(Object.keys(dadosDe(formularioDe(perfil, '(11) 90000-0000')))).toEqual([
      'nome_completo',
      'telefone',
      'data_nascimento',
    ])
  })

  it('carrega o próprio perfil e mostra a falha', async () => {
    const repo = fakeRepo()
    const vm = usePerfilViewModel({ repo, tr })
    expect(vm.carregando.value).toBe(true)
    await vm.carregar()
    expect(vm.perfil.value?.familia).toBe('Família Exemplo')
    expect(vm.carregando.value).toBe(false)

    repo.obter.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
  })

  it('edita, salva e volta', async () => {
    const repo = fakeRepo()
    const aoSalvar = vi.fn()
    const vm = useEditarPerfilViewModel({ repo, tr, formatarTelefone: (t) => `fone ${t}`, aoSalvar })
    await vm.carregar()
    expect(vm.pronto.value).toBe(true)
    expect(vm.email.value).toBe('pessoa@example.com')
    expect(vm.form.telefone).toBe('fone 11900000000')
    vm.form.nome_completo = 'Pessoa Nova'
    await vm.salvar()
    expect(repo.atualizar).toHaveBeenCalledWith(expect.objectContaining({ nome_completo: 'Pessoa Nova' }))
    expect(aoSalvar).toHaveBeenCalledOnce()
  })

  it('não mostra formulário vazio e aponta o campo recusado', async () => {
    const repo = fakeRepo()
    repo.obter.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    const aoSalvar = vi.fn()
    const vm = useEditarPerfilViewModel({ repo, tr, formatarTelefone: (t) => t ?? '', aoSalvar })
    await vm.carregar()
    expect(vm.pronto.value).toBe(false)

    repo.obter.mockResolvedValueOnce({ ...perfil, email: null })
    await vm.carregar()
    expect(vm.email.value).toBe('')
    repo.atualizar.mockRejectedValueOnce(
      new ApiError('ERR_VALIDACAO', 422, {}, [{ field: 'telefone', code: 'ERR_TELEFONE_INVALIDO', params: {} }]),
    )
    await vm.salvar()
    expect(vm.erros.value.telefone).toBe('errors.ERR_TELEFONE_INVALIDO')
    expect(aoSalvar).not.toHaveBeenCalled()
  })
})

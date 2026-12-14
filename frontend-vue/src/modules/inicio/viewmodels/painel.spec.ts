import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession } from '@/shared/session/session'
import type { MenuItem } from '@/shared/types/module'
import { chave, sessaoDto, tr } from '@/testing/fakes'
import { createPainelRepository, type PainelRepository } from '../repository/painel.repository'
import {
  contarNovos,
  destinoDaTarefa,
  diaDaSemana,
  diaDoMes,
  MESES,
  nomeDoMes,
  outrosModulos,
  quandoCurto,
} from '../use-cases/painel'
import { useAniversariantesViewModel } from './useAniversariantes.viewmodel'
import { usePainelViewModel } from './usePainel.viewmodel'

const menu: MenuItem[] = [
  { to: '/', labelKey: 'inicio.menu', icon: 'home', order: 0 },
  { to: '/membros', labelKey: 'membros.menu', icon: 'users', order: 20, acao: 'MembroListar' },
  { to: '/proprio', labelKey: 'x', icon: 'user', order: 25, acao: 'MembroListar', ocultaNoEscopo: 'Global' },
  { to: '/eventos', labelKey: 'eventos.menu', icon: 'event', order: 30 },
]

const pessoa = (id: string) => ({ id, nome: 'Pessoa Exemplo', data: '2026-12-18', idade: 41 })

function fakeRepo() {
  return {
    membro: vi.fn<PainelRepository['membro']>(async () => ({ eventos: [], inscricoes: 2, comunicados: [] })),
    administrativo: vi.fn<PainelRepository['administrativo']>(async () => ({
      membros: 30,
      eventos: 2,
      avisos: 3,
      tarefas: [],
    })),
    aniversariantes: vi.fn<PainelRepository['aniversariantes']>(async (mes) => ({
      mes: mes ?? 12,
      items: ['1', '2', '3', '4'].map(pessoa),
    })),
  } satisfies PainelRepository
}

function sessao(...acoes: string[]) {
  const session = createSession()
  session.ativar({ ...sessaoDto, permissoes: acoes.map((acao) => ({ acao, escopo: 'Global' as const })) }, chave)
  return session
}

describe('painel: regras', () => {
  it('formata datas e separa o que já tem cartão', () => {
    expect(quandoCurto('2026-12-17T19:30')).toBe('Qui • 17/12 • 19h30')
    expect(diaDaSemana('2026-12-18')).toBe('Sexta')
    expect(diaDaSemana('2026-12-19')).toBe('Sábado')
    expect(diaDoMes('2026-12-06')).toBe('06')
    expect(nomeDoMes(1)).toBe('Janeiro')
    expect(MESES).toHaveLength(12)
    expect(contarNovos([{ id: '1', titulo: 'a', data_publicacao: null, novo: true }])).toBe(1)
    expect(outrosModulos(menu).map((m) => m.to)).toEqual(['/membros', '/proprio'])
  })

  it('leva cada tarefa à tela que a resolve', () => {
    expect(destinoDaTarefa('CONVITES_SEM_USO', () => true).to).toBe('/usuarios')
    expect(destinoDaTarefa('CONVITES_SEM_USO', () => false).to).toBe('/membros')
    expect(destinoDaTarefa('AVISO_DA_SEMANA', () => false).to).toBe('/comunicados/novo')
  })

  it('usa os caminhos do contrato', async () => {
    const chamadas: string[] = []
    const api = createApiClient({
      devUserId: () => null,
      fetch: (async (url: string) => {
        chamadas.push(url)
        return new Response('{}', { status: 200 })
      }) as typeof fetch,
    })
    const repo = createPainelRepository(api)
    await repo.membro()
    await repo.administrativo()
    await repo.aniversariantes()
    await repo.aniversariantes(2)
    expect(chamadas).toEqual([
      '/api/painel/membro',
      '/api/painel/administrativo',
      '/api/aniversariantes',
      '/api/aniversariantes?mes=2',
    ])
  })
})

describe('usePainelViewModel', () => {
  it('sem permissão administrativa carrega o painel do membro', async () => {
    const repo = fakeRepo()
    const session = sessao('MembroListar')
    const vm = usePainelViewModel({ session, menu, repo, tr })
    await vm.carregar()
    expect(vm.nome.value).toBe('Exemplo 1')
    expect(vm.perfil.value).toBe('Admin')
    expect(vm.administrativo.value).toBe(false)
    expect(vm.atalhos.value.map((a) => a.to)).toEqual(['/membros', '/eventos'])
    expect(vm.membro.value?.inscricoes).toBe(2)
    expect(repo.administrativo).not.toHaveBeenCalled()
    expect(vm.carregando.value).toBe(false)
  })

  it('administração recebe contadores e uma prévia dos aniversariantes', async () => {
    const repo = fakeRepo()
    const vm = usePainelViewModel({ session: sessao('PainelAdministrativo', 'AniversarianteVer'), menu, repo, tr })
    await vm.carregar()
    expect(vm.gestao.value?.membros).toBe(30)
    expect(vm.aniversariantes.value?.items).toHaveLength(3)

    const semAniversario = fakeRepo()
    const outro = usePainelViewModel({ session: sessao('PainelAdministrativo'), menu, repo: semAniversario, tr })
    await outro.carregar()
    expect(semAniversario.aniversariantes).not.toHaveBeenCalled()
  })

  it('mostra o erro e sem sessão não tem nome', async () => {
    const repo = fakeRepo()
    repo.membro.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    const vm = usePainelViewModel({ session: createSession(), menu, repo, tr })
    expect(vm.nome.value).toBe('')
    await vm.carregar()
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
  })
})

describe('useAniversariantesViewModel', () => {
  it('carrega o mês atual, troca de mês e informa o erro', async () => {
    const repo = fakeRepo()
    const vm = useAniversariantesViewModel({ repo, tr })
    await vm.carregar()
    expect(vm.mes.value).toBe(12)
    expect(vm.itens.value).toHaveLength(4)
    await vm.carregar(3)
    expect(vm.mes.value).toBe(3)
    repo.aniversariantes.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.carregar(4)
    expect(vm.itens.value).toEqual([])
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
    expect(vm.carregando.value).toBe(false)
  })
})

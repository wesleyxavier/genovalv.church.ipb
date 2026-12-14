import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession } from '@/shared/session/session'
import { tr } from '@/testing/fakes'
import { createEventosRepository, type Evento, type EventosRepository } from './repository/eventos.repository'
import {
  dataPorExtenso,
  diaEMes,
  eventosDoDia,
  grade,
  horario,
  quando,
  situacaoDaInscricao,
  somarMes,
  tituloDoMes,
  tomDoEstado,
} from './use-cases/agenda'
import { camposDaTela, dadosDe, formularioDe, formularioVazio, validar } from './use-cases/formulario'
import { useAgendaViewModel } from './viewmodels/useAgenda.viewmodel'
import { useEventoViewModel } from './viewmodels/useEvento.viewmodel'
import { useEventoFormViewModel } from './viewmodels/useEventoForm.viewmodel'
import { useInscricoesViewModel } from './viewmodels/useInscricoes.viewmodel'

const evento: Evento = {
  id: 'e1',
  titulo: 'Conferência de Jovens',
  descricao: null,
  inicio: '2026-12-20T19:30',
  fim: '2026-12-20T21:00',
  local: 'Templo',
  responsavel: null,
  estado: 'PUBLICADO',
  encerrado: false,
  inscrito: false,
}

function fakeRepo() {
  return {
    doMes: vi.fn<EventosRepository['doMes']>(async () => [structuredClone(evento)]),
    obter: vi.fn<EventosRepository['obter']>(async () => structuredClone(evento)),
    criar: vi.fn<EventosRepository['criar']>(async () => ({ id: 'novo' })),
    atualizar: vi.fn<EventosRepository['atualizar']>(async () => undefined),
    publicar: vi.fn<EventosRepository['publicar']>(async () => undefined),
    cancelar: vi.fn<EventosRepository['cancelar']>(async () => undefined),
    inscrever: vi.fn<EventosRepository['inscrever']>(async () => undefined),
    desinscrever: vi.fn<EventosRepository['desinscrever']>(async () => undefined),
    inscricoes: vi.fn<EventosRepository['inscricoes']>(async () => ({ items: [evento], page: 1, page_size: 20, total: 1 })),
  } satisfies EventosRepository
}

describe('eventos: contrato e regras', () => {
  it('usa os caminhos do contrato', async () => {
    const chamadas: string[] = []
    const api = createApiClient({
      devUserId: () => null,
      fetch: (async (url: string, init: RequestInit) => {
        chamadas.push(`${init.method} ${url}`)
        return new Response('{"items":[]}', { status: 200 })
      }) as typeof fetch,
    })
    const repo = createEventosRepository(api)
    const dados = dadosDe(formularioVazio())
    expect(await repo.doMes('2026-12')).toEqual([])
    await repo.obter('e1')
    await repo.criar(dados, false)
    await repo.atualizar('e1', dados)
    await repo.publicar('e1')
    await repo.cancelar('e1')
    await repo.inscrever('e1')
    await repo.desinscrever('e1')
    await repo.inscricoes(1)
    expect(chamadas).toEqual([
      'GET /api/eventos?mes=2026-12',
      'GET /api/eventos/e1',
      'POST /api/eventos',
      'PUT /api/eventos/e1',
      'POST /api/eventos/e1/publicacao',
      'POST /api/eventos/e1/cancelamento',
      'PUT /api/eventos/e1/inscricao',
      'DELETE /api/eventos/e1/inscricao',
      'GET /api/inscricoes?page=1',
    ])
  })

  it('monta o calendário em semanas de domingo a sábado', () => {
    const dezembro = grade('2026-12')
    expect(dezembro).toHaveLength(5)
    expect(dezembro[0]![0]).toEqual({ data: '2026-11-29', dia: 29, noMes: false })
    expect(dezembro.at(-1)!.at(-1)!.data).toBe('2027-01-02')
    expect(grade('2026-02')).toHaveLength(4)
    expect(somarMes('2026-12', 1)).toBe('2027-01')
    expect(somarMes('2026-01', -1)).toBe('2025-12')
    expect(tituloDoMes('2026-12')).toBe('Dezembro 2026')
    expect(dataPorExtenso('2026-12-17')).toBe('Quinta-feira, 17 de dezembro de 2026')
    expect(diaEMes('2026-12-17')).toBe('17 de dezembro')
  })

  it('formata datas e situações', () => {
    expect(quando(evento)).toBe('20/12/2026 • 19h30')
    expect(horario(evento)).toBe('19h30 – 21h00')
    expect(horario({ ...evento, fim: evento.inicio })).toBe('19h30')
    expect(horario({ ...evento, fim: '2026-12-21T12:00' })).toBe('19h30 – 21/12/2026 • 12h00')
    const longo = { ...evento, fim: '2026-12-22T12:00' }
    expect(eventosDoDia([longo], '2026-12-21')).toHaveLength(1)
    expect(eventosDoDia([longo], '2026-12-19')).toHaveLength(0)
    expect(eventosDoDia([longo], '2026-12-23')).toHaveLength(0)
    expect(situacaoDaInscricao(evento)).toBe('CONFIRMADA')
    expect(situacaoDaInscricao({ ...evento, encerrado: true })).toBe('ENCERRADO')
    expect(situacaoDaInscricao({ ...evento, estado: 'CANCELADO' })).toBe('CANCELADO')
    expect(tomDoEstado('CANCELADO')).toBe('danger')
  })

  it('monta o formulário e valida as datas', () => {
    const form = formularioDe(evento)
    expect(validar(form)).toEqual({})
    expect(dadosDe({ ...form, data_fim: '' })).toMatchObject({ fim: '2026-12-20T21:00', descricao: null })
    const completo = formularioDe({ ...evento, descricao: 'd', local: null, responsavel: 'r' })
    expect(dadosDe(completo)).toMatchObject({ descricao: 'd', local: null, responsavel: 'r' })
    expect(Object.keys(validar(formularioVazio()))).toEqual(['titulo', 'data_inicio', 'hora_inicio', 'hora_fim'])
    expect(validar({ ...form, hora_fim: '18:00' })).toEqual({ hora_fim: 'errors.ERR_FIM_ANTES_DO_INICIO' })
    expect(camposDaTela({ inicio: 'a', fim: 'b', titulo: 't' })).toEqual({ titulo: 't', data_inicio: 'a', hora_fim: 'b' })
    expect(camposDaTela({ local: 'l' })).toEqual({ local: 'l' })
  })
})

describe('eventos: viewmodels', () => {
  it('navega no calendário e filtra pelo dia', async () => {
    const repo = fakeRepo()
    const session = createSession()
    const vm = useAgendaViewModel({ repo, session, tr, hoje: '2026-12-14' })
    expect(vm.gerencia.value).toBe(false)
    await vm.carregar()
    expect(vm.mes.value).toBe('2026-12')
    expect(vm.semanas.value).toHaveLength(5)
    expect(vm.quantidade('2026-12-20')).toBe(1)
    expect(vm.visiveis.value).toHaveLength(1)
    vm.escolher('2026-12-19')
    expect(vm.visiveis.value).toHaveLength(0)
    vm.modo.value = 'lista'
    expect(vm.visiveis.value).toHaveLength(1)
    vm.modo.value = 'mes'
    vm.escolher('2026-12-19')
    expect(vm.dia.value).toBeNull()
    vm.escolher('2026-12-20')
    await vm.mudarMes(1)
    expect(repo.doMes).toHaveBeenLastCalledWith('2027-01')
    expect(vm.dia.value).toBeNull()
    repo.doMes.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.mudarMes(-1)
    expect(vm.visiveis.value).toEqual([])
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
    expect(vm.carregando.value).toBe(false)
  })

  it('descarta a resposta de um mês que já não está na tela', async () => {
    const repo = fakeRepo()
    let liberar: (eventos: Evento[]) => void = () => undefined
    repo.doMes.mockImplementationOnce(() => new Promise<Evento[]>((resolve) => (liberar = resolve)))
    const vm = useAgendaViewModel({ repo, session: createSession(), tr, hoje: '2026-12-14' })
    const primeira = vm.carregar()
    // A segunda troca não espera a primeira: o pedido anterior é ignorado.
    const segunda = vm.mudarMes(1)
    liberar([])
    await Promise.all([primeira, segunda])
    expect(vm.carregando.value).toBe(false)
  })

  it('inscreve, desinscreve, publica e cancela', async () => {
    const repo = fakeRepo()
    const session = createSession()
    session.permissoes = [{ acao: 'EventoGerenciar', escopo: 'Global' }]
    const vm = useEventoViewModel({ id: 'e1', repo, session, tr })
    expect(vm.aberto.value).toBe(false)
    await vm.carregar()
    expect(vm.gerencia.value).toBe(true)
    expect(vm.aberto.value).toBe(true)
    await vm.inscrever()
    await vm.desinscrever()
    await vm.publicar()
    vm.confirmandoCancelamento.value = true
    await vm.cancelar()
    expect(vm.confirmandoCancelamento.value).toBe(false)
    for (const chamada of [repo.inscrever, repo.desinscrever, repo.publicar, repo.cancelar]) {
      expect(chamada).toHaveBeenCalledWith('e1')
    }
    repo.obter.mockResolvedValueOnce({ ...evento, encerrado: true })
    await vm.carregar()
    expect(vm.aberto.value).toBe(false)
  })

  it('cria e edita o evento', async () => {
    const repo = fakeRepo()
    const aoSalvar = vi.fn()
    const novo = useEventoFormViewModel({ repo, tr, aoSalvar })
    await novo.carregar()
    expect(novo.pronto.value).toBe(true)
    await novo.salvar(true)
    expect(repo.criar).not.toHaveBeenCalled()
    Object.assign(novo.form, formularioDe(evento))
    repo.criar.mockRejectedValueOnce(
      new ApiError('ERR_VALIDACAO', 422, {}, [{ field: 'fim', code: 'ERR_FIM_ANTES_DO_INICIO', params: {} }]),
    )
    await novo.salvar(true)
    expect(novo.erros.value).toEqual({ hora_fim: 'errors.ERR_FIM_ANTES_DO_INICIO' })
    await novo.salvar(false)
    expect(repo.criar).toHaveBeenLastCalledWith(expect.objectContaining({ titulo: evento.titulo }), false)
    expect(aoSalvar).toHaveBeenLastCalledWith('novo')

    const edicao = useEventoFormViewModel({ id: 'e1', repo, tr, aoSalvar })
    expect(edicao.carregando.value).toBe(true)
    await edicao.carregar()
    expect(edicao.estado.value).toBe('PUBLICADO')
    await edicao.salvar(false)
    expect(repo.publicar).not.toHaveBeenCalled()
    await edicao.salvar(true)
    expect(repo.atualizar).toHaveBeenCalledWith('e1', expect.objectContaining({ inicio: evento.inicio }))
    expect(repo.publicar).toHaveBeenCalledWith('e1')

    repo.obter.mockRejectedValueOnce(new ApiError('ERR_NAO_ENCONTRADO', 404))
    const falha = useEventoFormViewModel({ id: 'x', repo, tr, aoSalvar })
    await falha.carregar()
    expect(falha.pronto.value).toBe(false)
  })

  it('lista as próprias inscrições', async () => {
    const repo = fakeRepo()
    const vm = useInscricoesViewModel({ repo, tr })
    await vm.carregar()
    expect(vm.itens.value).toHaveLength(1)
    expect(vm.total.value).toBe(1)
    repo.inscricoes.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.carregar(2)
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
    expect(vm.pagina.value).toBe(1)
    expect(vm.tamanho.value).toBe(20)
    expect(vm.carregando.value).toBe(false)
  })
})

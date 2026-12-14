/**
 * Chamada online e offline. O cache cifrado guarda o pacote das turmas e a última chamada
 * vista ou alterada; toda gravação passa pela Outbox, que dá a `Idempotency-Key`.
 */
import type { OutboxDetalhe, OutboxItem, OutboxRequest, Sender } from '@/infrastructure/offline/outbox_queue'
import { ApiError, isRetriable } from '@/shared/http/apiError'
import type {
  Aluno,
  Chamada,
  Classe,
  EbdRepository,
  Folha,
  Pacote,
  ResultadoGravacao,
} from '../repository/ebd.repository'
import { caminhoChamada, chamadaVazia, lerCaminho, mesclar, montarEnvio } from './chamada'

export const TIPO_CHAMADA = 'ebd.chamada'

export interface EbdDeps {
  repo: EbdRepository
  cache: {
    put(id: string, value: unknown): Promise<void>
    get<T>(id: string): Promise<T | null>
    delete(id: string): Promise<void>
  }
  outbox: {
    enqueue(tipo: string, request: OutboxRequest): Promise<OutboxItem>
    detalhes(): Promise<OutboxDetalhe[]>
    flush(sender: Sender): Promise<void>
    retry(id: string): Promise<void>
    discard(id: string): Promise<void>
    onChange(ouvinte: () => void): () => void
    onSent(ouvinte: (item: OutboxItem, request: OutboxRequest, resposta: unknown) => unknown): () => void
  }
  sender: Sender
  userId: () => string | null
  online: () => boolean
  agora: () => Date
}

export type Origem = 'servidor' | 'aparelho'

export interface TurmaCarregada {
  classe: Classe
  alunos: Aluno[]
  chamada: Chamada
  origem: Origem
}

const chavePacote = (deps: EbdDeps) => `ebd.pacote:${deps.userId()}`
const chaveChamada = (deps: EbdDeps, classeId: string, data: string) =>
  `ebd.chamada:${deps.userId()}:${classeId}:${data}`

/** Só a falta de rede ou do servidor autoriza usar os dados do aparelho. */
async function comReserva<T>(deps: EbdDeps, servidor: () => Promise<T>, aparelho: () => Promise<T>): Promise<T> {
  if (!deps.online()) return aparelho()
  try {
    return await servidor()
  } catch (erro) {
    if (!(erro instanceof ApiError) || !isRetriable(erro) || erro.status === 401) throw erro
    return aparelho()
  }
}

export async function prepararPacote(deps: EbdDeps): Promise<Pacote> {
  const pacote = await deps.repo.pacote()
  await deps.cache.put(chavePacote(deps), pacote)
  return pacote
}

const pacoteLocal = (deps: EbdDeps) => deps.cache.get<Pacote>(chavePacote(deps))

/** Classes da tela inicial. `null`: sem rede e sem pacote no aparelho. */
export function carregarTurmas(deps: EbdDeps): Promise<{ classes: Classe[]; origem: Origem } | null> {
  return comReserva<{ classes: Classe[]; origem: Origem } | null>(
    deps,
    async () => ({ classes: await deps.repo.listarClasses(), origem: 'servidor' }),
    async () => {
      const pacote = await pacoteLocal(deps)
      return pacote && { classes: pacote.classes, origem: 'aparelho' }
    },
  )
}

async function itensDaChamada(deps: EbdDeps, classeId: string, data: string): Promise<OutboxDetalhe[]> {
  const caminho = caminhoChamada(classeId, data)
  return (await deps.outbox.detalhes()).filter((i) => i.request.path === caminho)
}

/** `null`: sem rede e sem esta turma no aparelho. */
export function carregarChamada(deps: EbdDeps, classeId: string, data: string): Promise<TurmaCarregada | null> {
  const chave = chaveChamada(deps, classeId, data)
  return comReserva<TurmaCarregada | null>(
    deps,
    async () => {
      const { classe, alunos, ...servidor }: Folha = await deps.repo.obterChamada(classeId, data)
      // Sem envio em aberto, o servidor é a verdade; com envio, as marcações locais valem.
      const emAberto = (await itensDaChamada(deps, classeId, data)).length > 0
      const chamada = emAberto ? mesclar(servidor, await deps.cache.get<Chamada>(chave)) : servidor
      await deps.cache.put(chave, chamada)
      return { classe, alunos, chamada, origem: 'servidor' }
    },
    async () => {
      const pacote = await pacoteLocal(deps)
      const turma = pacote?.classes.find((c) => c.id === classeId)
      if (!pacote || !turma) return null
      const { alunos, ...classe } = turma
      const doPacote = pacote.chamadas.find((c) => c.classe_id === classeId && c.data_aula === data)
      const chamada = mesclar(doPacote ?? chamadaVazia(classeId, data), await deps.cache.get<Chamada>(chave))
      return { classe, alunos, chamada, origem: 'aparelho' }
    },
  )
}

/** Resposta aceita pelo servidor: atualiza o aparelho. Usada também no envio em segundo plano. */
export async function aplicarResposta(deps: EbdDeps, item: OutboxItem, request: OutboxRequest, resposta: unknown) {
  const caminho = item.type === TIPO_CHAMADA ? lerCaminho(request.path) : null
  if (!caminho) return
  const { chamada } = resposta as ResultadoGravacao
  const chave = chaveChamada(deps, caminho.classeId, caminho.data)
  const outros = (await itensDaChamada(deps, caminho.classeId, caminho.data)).some((i) => i.id !== item.id)
  await deps.cache.put(chave, outros ? mesclar(chamada, await deps.cache.get<Chamada>(chave)) : chamada)
}

export type ResultadoSalvar =
  | { situacao: 'enviada'; avisos: string[] }
  | { situacao: 'pendente' }
  | { situacao: 'recusada'; codigo: string }

/**
 * Grava no aparelho e tenta enviar. O envio é um retrato completo, então substitui itens
 * recusados da mesma chamada. Uma recusa imediata volta para o formulário e não fica na fila.
 */
export async function salvarChamada(deps: EbdDeps, chamada: Chamada, alunos: Aluno[]): Promise<ResultadoSalvar> {
  const { classe_id: classeId, data_aula: data } = chamada
  await deps.cache.put(chaveChamada(deps, classeId, data), chamada)
  const antigos = await itensDaChamada(deps, classeId, data)
  const item = await deps.outbox.enqueue(TIPO_CHAMADA, {
    method: 'PUT',
    path: caminhoChamada(classeId, data),
    body: montarEnvio(chamada, alunos),
  })
  for (const antigo of antigos.filter((i) => i.status === 'falhou')) await deps.outbox.discard(antigo.id)

  let avisos: string[] = []
  const parar = deps.outbox.onSent((enviado, _, resposta) => {
    if (enviado.id === item.id) avisos = (resposta as ResultadoGravacao).warnings
  })
  try {
    if (deps.online()) await deps.outbox.flush(deps.sender)
  } finally {
    parar()
  }

  const restante = (await deps.outbox.detalhes()).find((i) => i.id === item.id)
  if (!restante) return { situacao: 'enviada', avisos }
  if (restante.status === 'pendente') return { situacao: 'pendente' }
  await deps.outbox.discard(item.id)
  return { situacao: 'recusada', codigo: restante.errorCode! }
}

export interface Pendencia {
  id: string
  status: OutboxItem['status']
  errorCode?: string
  classeId: string
  classeNome: string
  data: string
}

export async function listarPendencias(deps: EbdDeps): Promise<Pendencia[]> {
  const itens = await deps.outbox.detalhes()
  const pacote = itens.length ? await pacoteLocal(deps) : null
  return itens.flatMap(({ id, type, status, errorCode, request }) => {
    const caminho = type === TIPO_CHAMADA ? lerCaminho(request.path) : null
    if (!caminho) return []
    const classeNome = pacote?.classes.find((c) => c.id === caminho.classeId)?.nome ?? ''
    return [{ id, status, errorCode, classeId: caminho.classeId, classeNome, data: caminho.data }]
  })
}

export async function descartar(deps: EbdDeps, pendencia: Pendencia): Promise<void> {
  await deps.cache.delete(chaveChamada(deps, pendencia.classeId, pendencia.data))
  await deps.outbox.discard(pendencia.id)
}

export async function reenviar(deps: EbdDeps, id?: string): Promise<void> {
  if (id) await deps.outbox.retry(id)
  await deps.outbox.flush(deps.sender)
}

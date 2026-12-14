/** Consulta das escalas com rede ou com o pacote cifrado do aparelho (somente leitura). */
import { comReserva } from '@/shared/helpers/comReserva'
import type { Culto, EscalasRepository, Pacote, Periodo } from '../repository/escalas.repository'

export interface OfflineDeps {
  repo: Pick<EscalasRepository, 'listar' | 'pacote'>
  cache: {
    put(id: string, value: unknown): Promise<void>
    get<T>(id: string): Promise<T | null>
  }
  userId: () => string | null
  online: () => boolean
}

export interface Escalas {
  cultos: Culto[]
  /** Instante da última sincronização, somente quando os dados vêm do aparelho. */
  sincronizadoEm: string | null
}

const chavePacote = (deps: OfflineDeps) => `escalas.pacote:${deps.userId()}`

export async function prepararPacote(deps: OfflineDeps): Promise<void> {
  await deps.cache.put(chavePacote(deps), await deps.repo.pacote())
}

function doPacote(pacote: Pacote, periodo: Periodo): Culto[] {
  if (periodo === 'proximos') return pacote.cultos.filter((c) => c.data_culto >= pacote.hoje)
  return pacote.cultos.filter((c) => c.data_culto < pacote.hoje).reverse()
}

/** `null`: sem rede e sem pacote no aparelho. */
export function carregarEscalas(deps: OfflineDeps, periodo: Periodo): Promise<Escalas | null> {
  return comReserva<Escalas | null>(
    deps.online(),
    async () => {
      const cultos = await deps.repo.listar(periodo)
      // O que foi visto com rede fica guardado; falhar aqui não impede a consulta.
      await prepararPacote(deps).catch(() => undefined)
      return { cultos, sincronizadoEm: null }
    },
    async () => {
      const pacote = await deps.cache.get<Pacote>(chavePacote(deps))
      return pacote && { cultos: doPacote(pacote, periodo), sincronizadoEm: pacote.gerado_em }
    },
  )
}

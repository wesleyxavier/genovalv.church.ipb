/** Composition root da importação (somente com rede). */
import { i18n } from '@/app/i18n'
import { api } from '@/shared/http/apiClient'
import type { Tradutor } from '@/shared/types/tradutor'
import { createImportacaoRepository } from './repository/importacao.repository'
import { criarRetomada } from './use-cases/enviar'
import type { Analise, Pedido } from './use-cases/tipos'

export const importacaoRepo = createImportacaoRepository(api)
export const retomada = criarRetomada(localStorage)

const traduzir = i18n.global.t as (key: string, params?: Record<string, unknown>) => string
export const tradutor: Tradutor = {
  t: (key, params) => traduzir(key, params ?? {}),
  te: (key) => i18n.global.te(key),
}

export const estaOnline = () => navigator.onLine

/** Um worker por arquivo, criado só quando há o que ler (PRD §9). */
export function analisarNoWorker(pedido: Pedido): Promise<Analise> {
  const worker = new Worker(new URL('../../infrastructure/workers/importacao.worker.ts', import.meta.url), {
    type: 'module',
  })
  return new Promise<Analise>((resolve, reject) => {
    worker.onmessage = (evento: MessageEvent<Analise>) => resolve(evento.data)
    worker.onerror = () => reject(new Error('worker'))
    worker.postMessage(pedido)
  }).finally(() => worker.terminate())
}

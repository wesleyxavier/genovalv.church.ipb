/** Composition root das escalas: liga os use cases às implementações do navegador. */
import { i18n } from '@/app/i18n'
import { encryptedCache } from '@/infrastructure/offline'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import { createEscalasRepository } from './repository/escalas.repository'
import { type OfflineDeps, prepararPacote } from './use-cases/offline'

export const escalasRepo = createEscalasRepository(api)

export const offlineDeps: OfflineDeps = {
  repo: escalasRepo,
  cache: encryptedCache,
  userId: () => session.usuario?.id ?? null,
  online: () => navigator.onLine,
}

const traduzir = i18n.global.t as (key: string, params?: Record<string, unknown>) => string
export const tradutor: Tradutor = {
  t: (key, params) => traduzir(key, params ?? {}),
  te: (key) => i18n.global.te(key),
}

export const sincronizarEscalas = () => prepararPacote(offlineDeps)

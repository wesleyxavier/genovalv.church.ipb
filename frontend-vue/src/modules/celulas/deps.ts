/** Composition root das células (somente com rede). */
import { i18n } from '@/app/i18n'
import { api } from '@/shared/http/apiClient'
import type { Tradutor } from '@/shared/types/tradutor'
import { createCelulasRepository } from './repository/celulas.repository'

export const celulasRepo = createCelulasRepository(api)

const traduzir = i18n.global.t as (key: string, params?: Record<string, unknown>) => string
export const tradutor: Tradutor = {
  t: (key, params) => traduzir(key, params ?? {}),
  te: (key) => i18n.global.te(key),
}

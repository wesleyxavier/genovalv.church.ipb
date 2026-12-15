/** Composition root do financeiro (somente com rede: nada entra na Outbox). */
import { i18n } from '@/app/i18n'
import { api } from '@/shared/http/apiClient'
import type { Tradutor } from '@/shared/types/tradutor'
import { createFinanceiroRepository } from './repository/financeiro.repository'

export const financeiroRepo = createFinanceiroRepository(api)

const traduzir = i18n.global.t as (key: string, params?: Record<string, unknown>) => string
export const tradutor: Tradutor = {
  t: (key, params) => traduzir(key, params ?? {}),
  te: (key) => i18n.global.te(key),
}

export const estaOnline = () => navigator.onLine

/** A URL assinada responde com `content-disposition: attachment`. */
export function baixar(url: string) {
  const link = document.createElement('a')
  link.href = url
  link.download = ''
  link.click()
}

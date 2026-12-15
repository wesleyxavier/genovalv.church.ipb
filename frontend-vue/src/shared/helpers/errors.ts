import { ApiError } from '@/shared/http/apiError'

export interface Mensagem {
  key: string
  params: Record<string, unknown>
}

/** Traduz um erro em chave de i18n; código desconhecido vira mensagem genérica com o `trace_id`. */
export function mensagemDeErro(error: unknown, existe: (key: string) => boolean): Mensagem {
  if (error instanceof ApiError) {
    const key = `errors.${error.code}`
    if (existe(key)) return { key, params: error.params }
    return { key: 'errors.generico', params: { trace: error.traceId || '-' } }
  }
  return { key: 'errors.generico', params: { trace: '-' } }
}

/** `fields` da API 422 para `{ campo: chave }`, ligado ao `FormField`. */
export function errosDeCampo(error: unknown, existe: (key: string) => boolean): Record<string, string> {
  if (!(error instanceof ApiError)) return {}
  return Object.fromEntries(
    error.fields.map((f) => [f.field, existe(`errors.${f.code}`) ? `errors.${f.code}` : 'errors.campo']),
  )
}

export interface ApiFieldError {
  field: string
  code: string
  params?: Record<string, unknown>
}

/** Erro semântico da API: nunca carrega texto humano. */
export class ApiError extends Error {
  constructor(
    readonly code: string,
    readonly status: number,
    readonly params: Record<string, unknown> = {},
    readonly fields: ApiFieldError[] = [],
    readonly traceId = '',
  ) {
    super(code)
    this.name = 'ApiError'
  }

  get offline(): boolean {
    return this.status === 0
  }
}

/** `true` quando vale tentar de novo com a mesma `Idempotency-Key`. */
export function isRetriable(error: unknown): boolean {
  if (!(error instanceof ApiError)) return false
  if (error.code === 'ERR_IDEMPOTENCY_EM_ANDAMENTO') return true
  return error.status === 0 || error.status === 401 || error.status >= 500
}

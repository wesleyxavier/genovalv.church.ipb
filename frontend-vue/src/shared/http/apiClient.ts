import { uuidv7 } from '@/shared/helpers/uuid'
import { devUser } from '@/shared/session/devUser'
import { ApiError } from './apiError'

export interface Page<T> {
  items: T[]
  page: number
  page_size: number
  total: number
}

export interface RequestOptions {
  body?: unknown
  query?: Record<string, string | number | boolean | undefined>
  /** `true` gera uma chave nova; texto reutiliza a chave (Outbox). */
  idempotencyKey?: string | boolean
}

export interface ApiClientDeps {
  fetch?: typeof fetch
  devUserId?: () => string | null
  onUnauthorized?: () => void
}

export function createApiClient(deps: ApiClientDeps = {}) {
  let aoExpirar = deps.onUnauthorized

  async function request<T>(method: string, path: string, options: RequestOptions = {}): Promise<T> {
    const headers: Record<string, string> = { accept: 'application/json' }
    const devUserId = (deps.devUserId ?? devUser.get)()
    if (devUserId) headers['x-dev-user-id'] = devUserId
    if (options.body !== undefined) headers['content-type'] = 'application/json'
    if (options.idempotencyKey) {
      headers['idempotency-key'] = options.idempotencyKey === true ? uuidv7() : options.idempotencyKey
    }

    let response: Response
    try {
      response = await (deps.fetch ?? fetch)(`/api${path}${queryString(options.query)}`, {
        method,
        headers,
        credentials: 'same-origin',
        body: options.body === undefined ? undefined : JSON.stringify(options.body),
      })
    } catch {
      throw new ApiError('ERR_OFFLINE', 0)
    }

    const texto = await response.text()
    const json = parse(texto)
    if (response.ok) return json as T

    const erro = (json ?? {}) as {
      code?: string
      params?: Record<string, unknown>
      fields?: ApiError['fields']
      trace_id?: string
    }
    if (response.status === 401) aoExpirar?.()
    throw new ApiError(erro.code ?? 'ERR_INTERNO', response.status, erro.params, erro.fields, erro.trace_id)
  }

  return {
    request,
    get: <T>(path: string, query?: RequestOptions['query']) => request<T>('GET', path, { query }),
    post: <T>(path: string, body?: unknown, options?: RequestOptions) =>
      request<T>('POST', path, { ...options, body }),
    put: <T>(path: string, body?: unknown, options?: RequestOptions) =>
      request<T>('PUT', path, { ...options, body }),
    delete: <T>(path: string, options?: RequestOptions) => request<T>('DELETE', path, options),
    /** Registrado pela aplicação: sessão expirada leva à tela de acesso. */
    onUnauthorized(handler: () => void) {
      aoExpirar = handler
    },
  }
}

export type ApiClient = ReturnType<typeof createApiClient>

function queryString(query: RequestOptions['query']): string {
  const params = new URLSearchParams()
  for (const [chave, valor] of Object.entries(query ?? {})) {
    if (valor !== undefined && valor !== '') params.set(chave, String(valor))
  }
  const texto = params.toString()
  return texto ? `?${texto}` : ''
}

function parse(texto: string): unknown {
  if (!texto) return undefined
  try {
    return JSON.parse(texto)
  } catch {
    return undefined
  }
}

export const api = createApiClient()

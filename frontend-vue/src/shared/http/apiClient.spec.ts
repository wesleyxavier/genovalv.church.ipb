import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from './apiClient'
import { isRetriable } from './apiError'

const resposta = (status: number, corpo?: unknown) =>
  new Response(corpo === undefined ? null : typeof corpo === 'string' ? corpo : JSON.stringify(corpo), { status })

function cliente(response: Response, devUserId: string | null = 'u1') {
  const fetch = vi.fn<typeof globalThis.fetch>().mockResolvedValue(response)
  const onUnauthorized = vi.fn()
  return { fetch, onUnauthorized, api: createApiClient({ fetch, devUserId: () => devUserId, onUnauthorized }) }
}

describe('apiClient', () => {
  it('monta caminho, query, headers dev e corpo', async () => {
    const { api, fetch } = cliente(resposta(201, { id: '1' }))
    expect(await api.post('/membros', { a: 1 }, { idempotencyKey: true })).toEqual({ id: '1' })
    const [url, init] = fetch.mock.calls[0]!
    expect(url).toBe('/api/membros')
    expect(init!.headers).toMatchObject({ 'x-dev-user-id': 'u1', 'content-type': 'application/json' })
    expect((init!.headers as Record<string, string>)['idempotency-key']).toHaveLength(36)
  })

  it('omite valores vazios da query e reutiliza a chave informada', async () => {
    const { api, fetch } = cliente(resposta(204), null)
    await api.request('DELETE', '/x', { query: { page: 2, q: '', z: undefined }, idempotencyKey: 'k' })
    const [url, init] = fetch.mock.calls[0]!
    expect(url).toBe('/api/x?page=2')
    expect(init!.headers).toEqual({ accept: 'application/json', 'idempotency-key': 'k' })
  })

  it('converte o erro semântico em ApiError', async () => {
    const { api } = cliente(
      resposta(422, { code: 'ERR_VALIDACAO', params: {}, fields: [{ field: 'cpf', code: 'X' }], trace_id: 't' }),
    )
    await expect(api.put('/x', {})).rejects.toMatchObject({
      code: 'ERR_VALIDACAO',
      status: 422,
      traceId: 't',
      fields: [{ field: 'cpf', code: 'X' }],
    })
  })

  it('avisa a sessão expirada e trata corpo que não é JSON', async () => {
    const { api, onUnauthorized } = cliente(resposta(401, '<html>'))
    await expect(api.get('/x')).rejects.toMatchObject({ code: 'ERR_INTERNO', status: 401 })
    expect(onUnauthorized).toHaveBeenCalled()
  })

  it('trata falha de rede como offline', async () => {
    const api = createApiClient({ fetch: vi.fn().mockRejectedValue(new TypeError()), devUserId: () => null })
    const erro = await api.delete('/x').catch((e) => e)
    expect(erro).toMatchObject({ code: 'ERR_OFFLINE', offline: true })
    expect(isRetriable(erro)).toBe(true)
    expect(isRetriable(new Error())).toBe(false)
  })
})

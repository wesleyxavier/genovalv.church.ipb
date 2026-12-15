// @vitest-environment node
import { IDBFactory } from 'fake-indexeddb'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { uuidv7 } from '@/shared/helpers/uuid'
import { ApiError } from '@/shared/http/apiError'
import { createDbProvider, type DbProvider, run } from './indexeddb'
import { ChaveIndisponivelError, EncryptedCache, importKey } from './indexeddb_cipher'
import { OutboxQueue } from './outbox_queue'

const B64 = btoa('k'.repeat(32))
let db: DbProvider
let key: CryptoKey | null
let userId: string | null

beforeEach(async () => {
  const factory = new IDBFactory()
  db = createDbProvider(() => factory)
  key = await importKey(B64)
  userId = 'u1'
})

const fila = () => {
  let tempo = 0
  return new OutboxQueue({ db, key: () => key, userId: () => userId, newId: () => uuidv7(++tempo) })
}
const bruto = async (store: 'cache' | 'outbox') => JSON.stringify(await run(db, store, 'readonly', (s) => s.getAll()))

describe('indexeddb_cipher', () => {
  it('importa uma chave não exportável', async () => {
    expect(key!.extractable).toBe(false)
    await expect(crypto.subtle.exportKey('raw', key!)).rejects.toThrow()
  })

  it('grava sem texto claro e lê de volta', async () => {
    const cache = new EncryptedCache(db, () => key)
    await cache.put('pacote', { nome: 'Pessoa Exemplo' })
    expect(await bruto('cache')).not.toContain('Exemplo')
    expect(await cache.get('pacote')).toEqual({ nome: 'Pessoa Exemplo' })
    expect(await cache.get('outro')).toBeNull()
    key = await importKey(btoa('z'.repeat(32)))
    expect(await cache.get('pacote')).toBeNull()
    await cache.delete('pacote')
    await cache.put('x', 1)
    await cache.clear()
    expect(await cache.get('x')).toBeNull()
  })

  it('bloqueia sem chave', async () => {
    key = null
    const cache = new EncryptedCache(db, () => key)
    await expect(cache.put('a', 1)).rejects.toBeInstanceOf(ChaveIndisponivelError)
    await expect(cache.get('a')).rejects.toBeInstanceOf(ChaveIndisponivelError)
  })
})

describe('OutboxQueue', () => {
  const pedido = { method: 'PUT' as const, path: '/ebd/x', body: { observacao: 'Pessoa Exemplo' } }

  it('cifra o corpo e usa o id como Idempotency-Key', async () => {
    const outbox = fila()
    const mudou = vi.fn()
    const parar = outbox.onChange(mudou)
    const item = await outbox.enqueue('ebd.chamada', pedido)
    expect(mudou).toHaveBeenCalledOnce()
    expect(await bruto('outbox')).not.toContain('Exemplo')
    expect(await outbox.list()).toEqual([item])
    const sender = vi.fn(async () => undefined)
    await Promise.all([outbox.flush(sender), outbox.flush(sender)])
    expect(sender).toHaveBeenCalledExactlyOnceWith(pedido, item.id)
    expect(await outbox.count()).toBe(0)
    parar()
    await outbox.enqueue('ebd.chamada', pedido)
    expect(mudou).toHaveBeenCalledTimes(2)
  })

  it.each([
    new ApiError('ERR_OFFLINE', 0),
    new ApiError('ERR_NAO_AUTENTICADO', 401),
    new ApiError('ERR_INTERNO', 500),
    new ApiError('ERR_IDEMPOTENCY_EM_ANDAMENTO', 409),
  ])('mantém pendente e para em %s', async (erro) => {
    const outbox = fila()
    await outbox.enqueue('a', pedido)
    await outbox.enqueue('b', pedido)
    const sender = vi.fn().mockRejectedValue(erro)
    await outbox.flush(sender)
    expect(sender).toHaveBeenCalledOnce()
    expect((await outbox.list()).map((i) => i.status)).toEqual(['pendente', 'pendente'])
  })

  it('mantém visível o item recusado, com repetição e descarte', async () => {
    const outbox = fila()
    const item = await outbox.enqueue('a', pedido)
    const sender = vi.fn().mockRejectedValueOnce(new ApiError('ERR_VALIDACAO', 422))
    await outbox.flush(sender)
    expect((await outbox.list())[0]).toMatchObject({ status: 'falhou', errorCode: 'ERR_VALIDACAO' })
    await outbox.flush(sender)
    expect(sender).toHaveBeenCalledOnce()
    await outbox.retry(item.id)
    await outbox.retry('inexistente')
    expect((await outbox.list())[0]!.status).toBe('pendente')
    await outbox.discard(item.id)
    expect(await outbox.count()).toBe(0)
  })

  it('não envia nem conta itens de outro usuário', async () => {
    const outbox = fila()
    await outbox.enqueue('a', pedido)
    userId = 'u2'
    const sender = vi.fn()
    await outbox.flush(sender)
    expect(await outbox.count()).toBe(0)
    expect(sender).not.toHaveBeenCalled()
  })

  it('exige chave para enfileirar e não envia sem ela', async () => {
    const outbox = fila()
    await outbox.enqueue('a', pedido)
    key = null
    const sender = vi.fn()
    await outbox.flush(sender)
    expect(sender).not.toHaveBeenCalled()
    await expect(outbox.enqueue('a', pedido)).rejects.toBeInstanceOf(ChaveIndisponivelError)
    expect(await outbox.count()).toBe(1)
  })

  it('entrega a resposta aos ouvintes e decifra os itens', async () => {
    const outbox = fila()
    const item = await outbox.enqueue('a', pedido)
    expect(await outbox.detalhes()).toEqual([{ ...item, request: pedido }])
    const ouvinte = vi.fn()
    const parar = outbox.onSent(ouvinte)
    outbox.onSent(() => {
      throw new Error('ouvinte com falha')
    })
    await outbox.flush(async () => 'resposta')
    expect(ouvinte).toHaveBeenCalledExactlyOnceWith(item, pedido, 'resposta')
    expect(await outbox.count()).toBe(0)
    parar()
    key = null
    expect(await outbox.detalhes()).toEqual([])
  })

  it('envia na mesma rodada o item enfileirado durante o envio', async () => {
    const outbox = fila()
    await outbox.enqueue('a', pedido)
    const sender = vi.fn(async () => {
      if (sender.mock.calls.length === 1) await outbox.enqueue('b', pedido)
    })
    await outbox.flush(sender)
    expect(sender).toHaveBeenCalledTimes(2)
    expect(await outbox.count()).toBe(0)
  })
})

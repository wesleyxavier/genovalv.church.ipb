/**
 * Fila persistente e genérica de mutações offline. O `id` do item é a `Idempotency-Key`
 * (UUID v7), gerada antes da gravação. O corpo fica cifrado; cada item pertence a um usuário
 * e só é enviado na sessão desse usuário.
 */
import { isRetriable } from '@/shared/http/apiError'
import { type DbProvider, run } from './indexeddb'
import { ChaveIndisponivelError, type Cifrado, decryptJson, encryptJson } from './indexeddb_cipher'

export interface OutboxRequest {
  method: 'POST' | 'PUT' | 'DELETE'
  /** Caminho relativo a `/api`. */
  path: string
  body?: unknown
}

export interface OutboxItem {
  id: string
  userId: string
  /** Identifica o módulo e a operação, por exemplo `ebd.chamada`. */
  type: string
  status: 'pendente' | 'falhou'
  errorCode?: string
  createdAt: string
}

type Registro = OutboxItem & { payload: Cifrado }
export type Sender = (request: OutboxRequest, idempotencyKey: string) => Promise<unknown>

export interface OutboxDeps {
  db: DbProvider
  key: () => CryptoKey | null
  userId: () => string | null
  newId: () => string
  now?: () => Date
}

export class OutboxQueue {
  private emAndamento: Promise<void> | null = null
  private readonly ouvintes = new Set<() => void>()

  constructor(private readonly deps: OutboxDeps) {}

  onChange(ouvinte: () => void): () => void {
    this.ouvintes.add(ouvinte)
    return () => this.ouvintes.delete(ouvinte)
  }

  async enqueue(type: string, request: OutboxRequest): Promise<OutboxItem> {
    const key = this.deps.key()
    const userId = this.deps.userId()
    if (!key || !userId) throw new ChaveIndisponivelError()
    const item: OutboxItem = {
      id: this.deps.newId(),
      userId,
      type,
      status: 'pendente',
      createdAt: (this.deps.now?.() ?? new Date()).toISOString(),
    }
    await this.salvar({ ...item, payload: await encryptJson(key, request) })
    return item
  }

  /** Itens do usuário atual, na ordem de criação. */
  async list(): Promise<OutboxItem[]> {
    return (await this.registros()).map((registro) => {
      const item: Partial<Registro> = { ...registro }
      delete item.payload
      return item as OutboxItem
    })
  }

  async count(): Promise<number> {
    return (await this.registros()).length
  }

  /** Envia os pendentes em ordem. Chamadas concorrentes compartilham o mesmo envio. */
  flush(sender: Sender): Promise<void> {
    this.emAndamento ??= this.enviar(sender).finally(() => (this.emAndamento = null))
    return this.emAndamento
  }

  async retry(id: string): Promise<void> {
    const registro = (await this.registros()).find((r) => r.id === id)
    if (registro) await this.salvar({ ...registro, status: 'pendente', errorCode: undefined })
  }

  async discard(id: string): Promise<void> {
    await run(this.deps.db, 'outbox', 'readwrite', (s) => s.delete(id))
    this.notificar()
  }

  private async enviar(sender: Sender): Promise<void> {
    const key = this.deps.key()
    if (!key) return
    for (const registro of await this.registros()) {
      if (registro.status !== 'pendente') continue
      try {
        await sender(await decryptJson<OutboxRequest>(key, registro.payload), registro.id)
        await this.discard(registro.id)
      } catch (error) {
        // Sem rede, sessão expirada ou erro do servidor: para e tenta depois.
        if (isRetriable(error)) return
        const code = (error as { code?: string }).code ?? 'ERR_INTERNO'
        await this.salvar({ ...registro, status: 'falhou', errorCode: code })
      }
    }
  }

  private async registros(): Promise<Registro[]> {
    const userId = this.deps.userId()
    const todos = await run<Registro[]>(this.deps.db, 'outbox', 'readonly', (s) => s.getAll())
    return todos.filter((r) => r.userId === userId)
  }

  private async salvar(registro: Registro): Promise<void> {
    await run(this.deps.db, 'outbox', 'readwrite', (s) => s.put(registro))
    this.notificar()
  }

  private notificar(): void {
    this.ouvintes.forEach((ouvinte) => ouvinte())
  }
}

/**
 * AES-GCM-256 com a chave de `/api/auth/me` (PRD §9). A `CryptoKey` é não exportável
 * e vive somente em memória: depois de um F5 offline os dados ficam bloqueados.
 */
import { type DbProvider, run } from './indexeddb'

export interface Cifrado {
  iv: Uint8Array<ArrayBuffer>
  data: ArrayBuffer
}

export class ChaveIndisponivelError extends Error {
  constructor() {
    super('chave offline indisponivel')
  }
}

export function importKey(base64: string): Promise<CryptoKey> {
  const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0))
  return crypto.subtle.importKey('raw', bytes, 'AES-GCM', false, ['encrypt', 'decrypt'])
}

export async function encryptJson(key: CryptoKey, value: unknown): Promise<Cifrado> {
  const iv = crypto.getRandomValues(new Uint8Array(12))
  const plain = new TextEncoder().encode(JSON.stringify(value))
  return { iv, data: await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, plain) }
}

export async function decryptJson<T>(key: CryptoKey, cifrado: Cifrado): Promise<T> {
  const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: cifrado.iv }, key, cifrado.data)
  return JSON.parse(new TextDecoder().decode(plain)) as T
}

/** Cache local cifrado. As fases EBD e Escalas guardam aqui os pacotes offline. */
export class EncryptedCache {
  constructor(
    private readonly db: DbProvider,
    private readonly key: () => CryptoKey | null,
  ) {}

  async put(id: string, value: unknown): Promise<void> {
    const cifrado = await encryptJson(this.requireKey(), value)
    await run(this.db, 'cache', 'readwrite', (s) => s.put({ id, ...cifrado }))
  }

  /** `null` quando não existe ou quando foi cifrado com outra chave. */
  async get<T>(id: string): Promise<T | null> {
    const key = this.requireKey()
    const row = await run<(Cifrado & { id: string }) | undefined>(this.db, 'cache', 'readonly', (s) => s.get(id))
    if (!row) return null
    return decryptJson<T>(key, row).catch(() => null)
  }

  async delete(id: string): Promise<void> {
    await run(this.db, 'cache', 'readwrite', (s) => s.delete(id))
  }

  async clear(): Promise<void> {
    await run(this.db, 'cache', 'readwrite', (s) => s.clear())
  }

  private requireKey(): CryptoKey {
    const key = this.key()
    if (!key) throw new ChaveIndisponivelError()
    return key
  }
}

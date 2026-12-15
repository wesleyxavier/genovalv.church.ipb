/** Acesso mínimo ao IndexedDB. Stores: `cache` (dados offline) e `outbox` (mutações pendentes). */
export type StoreName = 'cache' | 'outbox'

export const DB_NAME = 'genova'
const DB_VERSION = 1

export type DbProvider = () => Promise<IDBDatabase>

export function createDbProvider(factory: () => IDBFactory = () => indexedDB, name = DB_NAME): DbProvider {
  let db: Promise<IDBDatabase> | null = null
  return () =>
    (db ??= new Promise((resolve, reject) => {
      const request = factory().open(name, DB_VERSION)
      request.onupgradeneeded = () => {
        for (const store of ['cache', 'outbox']) request.result.createObjectStore(store, { keyPath: 'id' })
      }
      request.onsuccess = () => resolve(request.result)
      request.onerror = () => {
        db = null
        reject(request.error)
      }
    }))
}

/** Executa uma operação em uma transação e resolve depois do commit. */
export async function run<T>(
  provider: DbProvider,
  store: StoreName,
  mode: IDBTransactionMode,
  operation: (objectStore: IDBObjectStore) => IDBRequest<T>,
): Promise<T> {
  const db = await provider()
  return new Promise((resolve, reject) => {
    const transaction = db.transaction(store, mode)
    const request = operation(transaction.objectStore(store))
    transaction.oncomplete = () => resolve(request.result)
    transaction.onabort = () => reject(transaction.error)
  })
}

/** Instâncias compartilhadas do armazenamento offline, ligadas à sessão atual. */
import { uuidv7 } from '@/shared/helpers/uuid'
import { session } from '@/shared/session/session'
import { createDbProvider } from './indexeddb'
import { EncryptedCache } from './indexeddb_cipher'
import { OutboxQueue } from './outbox_queue'

const db = createDbProvider()

export const encryptedCache = new EncryptedCache(db, () => session.key)

export const outbox = new OutboxQueue({
  db,
  key: () => session.key,
  userId: () => session.usuario?.id ?? null,
  newId: () => uuidv7(),
})

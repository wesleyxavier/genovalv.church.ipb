/** Composition root do acesso: liga os use cases às implementações do navegador. */
import { encryptedCache, outbox } from '@/infrastructure/offline'
import { importKey } from '@/infrastructure/offline/indexeddb_cipher'
import { enviarMutacao } from '@/shared/http/enviarMutacao'
import { devUser } from '@/shared/session/devUser'
import { session } from '@/shared/session/session'
import { createAuthRepository } from './repository/auth.repository'
import type { SessaoDeps } from './use-cases/carregar-sessao'
import type { SairDeps } from './use-cases/sair'

export const sessaoDeps: SessaoDeps = { repo: createAuthRepository(), session, devUser, importKey }

export const sairDeps: SairDeps = {
  ...sessaoDeps,
  outbox,
  cache: encryptedCache,
  sender: enviarMutacao,
  online: () => navigator.onLine,
}

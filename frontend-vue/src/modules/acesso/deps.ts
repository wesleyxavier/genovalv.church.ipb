/** Composition root do acesso: liga os use cases às implementações do navegador. */
import { encryptedCache, outbox } from '@/infrastructure/offline'
import { importKey } from '@/infrastructure/offline/indexeddb_cipher'
import { enviarMutacao } from '@/shared/http/enviarMutacao'
import { devUser } from '@/shared/session/devUser'
import { session } from '@/shared/session/session'
import { createAuthRepository } from './repository/auth.repository'
import type { AtivarDeps } from './use-cases/ativar'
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

export const ativarDeps: AtivarDeps = { ...sessaoDeps, outbox, cache: encryptedCache }

/** Mesmas travas do "Sair", apagando as sessões de todos os aparelhos. */
export const encerrarDeps: SairDeps = {
  ...sairDeps,
  repo: { ...sessaoDeps.repo, logout: () => sessaoDeps.repo.encerrarSessoes() },
}

const CHAVE_EMAIL = 'genova.acesso.email'

/** "Lembrar-me": guarda somente o e-mail, e só quando a pessoa marca. */
export const lembranca = {
  get: () => localStorage.getItem(CHAVE_EMAIL),
  set: (email: string) => localStorage.setItem(CHAVE_EMAIL, email),
  clear: () => localStorage.removeItem(CHAVE_EMAIL),
}

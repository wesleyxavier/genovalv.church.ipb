import { ApiError } from '@/shared/http/apiError'
import type { DevUserStore } from '@/shared/session/devUser'
import type { Session, StatusSessao } from '@/shared/session/session'
import type { AuthRepository } from '../repository/auth.repository'

export interface SessaoDeps {
  repo: AuthRepository
  session: Session
  devUser: DevUserStore
  importKey: (base64: string) => Promise<CryptoKey>
}

/** Consulta `/api/auth/me` e guarda a chave offline somente em memória. */
export async function carregarSessao(deps: SessaoDeps): Promise<StatusSessao> {
  const { repo, session, devUser, importKey } = deps
  if (!devUser.get()) {
    session.encerrar()
    return session.status
  }
  try {
    const { indexeddb_key_b64, ...dados } = await repo.me()
    session.ativar(dados, await importKey(indexeddb_key_b64))
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) {
      // Sessão inválida pede novo acesso; a Outbox permanece no aparelho.
      devUser.clear()
      session.encerrar()
    } else {
      session.encerrar(error instanceof ApiError && error.offline ? 'offline' : 'indisponivel')
    }
  }
  return session.status
}

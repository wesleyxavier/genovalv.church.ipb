import type { Sender } from '@/infrastructure/offline/outbox_queue'
import type { SessaoDeps } from './carregar-sessao'

export interface SairDeps extends Pick<SessaoDeps, 'repo' | 'session' | 'devUser'> {
  outbox: { count(): Promise<number>; flush(sender: Sender): Promise<void> }
  cache: { clear(): Promise<void> }
  sender: Sender
  online: () => boolean
}

export type ResultadoSaida = { saiu: true } | { saiu: false; pendentes: number }

/** Logout bloqueado enquanto houver itens na Outbox (spec `auth-rbac`). */
export async function sair(deps: SairDeps): Promise<ResultadoSaida> {
  let pendentes = await deps.outbox.count()
  if (pendentes && deps.online()) {
    await deps.outbox.flush(deps.sender)
    pendentes = await deps.outbox.count()
  }
  if (pendentes) return { saiu: false, pendentes }

  await deps.repo.logout()
  await deps.cache.clear()
  deps.devUser.clear()
  deps.session.encerrar()
  return { saiu: true }
}

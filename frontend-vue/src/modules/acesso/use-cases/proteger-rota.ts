import type { RouteLocationNormalized, RouteLocationRaw } from 'vue-router'
import type { Session } from '@/shared/session/session'

type Destino = Pick<RouteLocationNormalized, 'name' | 'fullPath' | 'meta'>

/** Guard de navegação. O backend continua sendo a autoridade sobre permissões. */
export async function protegerRota(
  to: Destino,
  session: Session,
  carregar: () => Promise<unknown>,
): Promise<true | RouteLocationRaw> {
  if (session.status === 'desconhecida') await carregar()

  if (to.meta.public) return session.status === 'ativa' && to.name === 'acesso' ? { path: '/' } : true
  if (session.status === 'anonima') {
    return { name: 'acesso', query: to.fullPath === '/' ? {} : { destino: to.fullPath } }
  }
  // Offline ou indisponível: a aplicação mostra a tela de bloqueio sobre qualquer rota.
  if (session.status !== 'ativa') return true
  return session.pode(to.meta.acao) ? true : { name: 'acesso-negado' }
}

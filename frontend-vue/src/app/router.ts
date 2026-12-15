import { createRouter, createWebHistory, type RouterHistory } from 'vue-router'
import { sessaoDeps } from '@/modules/acesso/deps'
import { carregarSessao } from '@/modules/acesso/use-cases/carregar-sessao'
import { protegerRota } from '@/modules/acesso/use-cases/proteger-rota'
import { useRouteFocus } from '@/shared/composables/useRouteFocus'
import { i18n } from './i18n'
import { registry } from './module-registry'

export function createAppRouter(history: RouterHistory = createWebHistory()) {
  const router = createRouter({ history, routes: registry.routes, scrollBehavior: () => ({ top: 0 }) })
  router.beforeEach((to) => protegerRota(to, sessaoDeps.session, () => carregarSessao(sessaoDeps)))
  const traduzir = i18n.global.t as (key: string) => string
  useRouteFocus(router, traduzir)
  return router
}

import type { AppModule } from '@/shared/types/module'

export default {
  id: 'acesso',
  routes: [
    {
      path: '/acesso',
      name: 'acesso',
      component: () => import('./views/Acesso.page.vue'),
      meta: { titleKey: 'acesso.title', public: true, layout: 'blank' },
    },
    {
      path: '/recuperar',
      name: 'recuperar',
      component: () => import('./views/Recuperar.page.vue'),
      meta: { titleKey: 'acesso.recuperar.title', public: true, layout: 'blank' },
    },
    {
      path: '/ativar',
      name: 'ativar',
      component: () => import('./views/Ativar.page.vue'),
      meta: { titleKey: 'acesso.ativar.title', public: true, layout: 'blank' },
    },
    {
      path: '/acesso-negado',
      name: 'acesso-negado',
      component: () => import('./views/AcessoNegado.page.vue'),
      meta: { titleKey: 'acesso.negado.title' },
    },
    {
      path: '/:caminho(.*)*',
      name: 'nao-encontrada',
      component: () => import('./views/NaoEncontrada.page.vue'),
      meta: { titleKey: 'acesso.naoEncontrada.title' },
    },
  ],
} satisfies AppModule

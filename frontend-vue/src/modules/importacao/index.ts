import type { AppModule } from '@/shared/types/module'

export default {
  id: 'importacao',
  routes: [
    {
      path: '/importacao',
      name: 'importacao',
      component: () => import('./views/Importacao.page.vue'),
      meta: { titleKey: 'importacao.title', acao: 'Importar' },
    },
  ],
  menu: [
    {
      to: '/importacao',
      labelKey: 'importacao.menu',
      descriptionKey: 'importacao.descricao',
      icon: 'upload',
      order: 70,
      acao: 'Importar',
    },
  ],
} satisfies AppModule

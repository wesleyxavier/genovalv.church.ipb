import type { AppModule } from '@/shared/types/module'

/** Provisório: a fase deste módulo troca o componente e acrescenta rotas. */
export default {
  id: 'importacao',
  routes: [
    {
      path: '/importacao',
      name: 'importacao',
      component: () => import('@/shared/components/organisms/ModuloEmBreve.page.vue'),
      props: { icon: 'upload' },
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

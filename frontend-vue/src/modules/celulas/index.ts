import type { AppModule } from '@/shared/types/module'

/** Provisório: a fase deste módulo troca o componente e acrescenta rotas. */
export default {
  id: 'celulas',
  routes: [
    {
      path: '/celulas',
      name: 'celulas',
      component: () => import('@/shared/components/organisms/ModuloEmBreve.page.vue'),
      props: { icon: 'group' },
      meta: { titleKey: 'celulas.title', acao: 'CelulaConsultar' },
    },
  ],
  menu: [
    {
      to: '/celulas',
      labelKey: 'celulas.menu',
      descriptionKey: 'celulas.descricao',
      icon: 'group',
      order: 50,
      acao: 'CelulaConsultar',
    },
  ],
} satisfies AppModule

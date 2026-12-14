import type { AppModule } from '@/shared/types/module'

/** Provisório: a fase deste módulo troca o componente e acrescenta rotas. */
export default {
  id: 'ebd',
  routes: [
    {
      path: '/ebd',
      name: 'ebd',
      component: () => import('@/shared/components/organisms/ModuloEmBreve.page.vue'),
      props: { icon: 'book' },
      meta: { titleKey: 'ebd.title', acao: 'EbdConsultar' },
    },
  ],
  menu: [
    {
      to: '/ebd',
      labelKey: 'ebd.menu',
      descriptionKey: 'ebd.descricao',
      icon: 'book',
      order: 30,
      acao: 'EbdConsultar',
    },
  ],
} satisfies AppModule

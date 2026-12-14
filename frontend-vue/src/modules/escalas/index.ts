import type { AppModule } from '@/shared/types/module'

/** Provisório: a fase deste módulo troca o componente e acrescenta rotas. */
export default {
  id: 'escalas',
  routes: [
    {
      path: '/escalas',
      name: 'escalas',
      component: () => import('@/shared/components/organisms/ModuloEmBreve.page.vue'),
      props: { icon: 'calendar' },
      meta: { titleKey: 'escalas.title', acao: 'EscalaConsultar' },
    },
  ],
  menu: [
    {
      to: '/escalas',
      labelKey: 'escalas.menu',
      descriptionKey: 'escalas.descricao',
      icon: 'calendar',
      order: 40,
      acao: 'EscalaConsultar',
    },
  ],
} satisfies AppModule

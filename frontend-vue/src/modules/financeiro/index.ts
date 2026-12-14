import type { AppModule } from '@/shared/types/module'

/** Provisório: a fase deste módulo troca o componente e acrescenta rotas. */
export default {
  id: 'financeiro',
  routes: [
    {
      path: '/financeiro',
      name: 'financeiro',
      component: () => import('@/shared/components/organisms/ModuloEmBreve.page.vue'),
      props: { icon: 'money' },
      meta: { titleKey: 'financeiro.title', acao: 'FinanceiroVerBalancete' },
    },
  ],
  menu: [
    {
      to: '/financeiro',
      labelKey: 'financeiro.menu',
      descriptionKey: 'financeiro.descricao',
      icon: 'money',
      order: 60,
      acao: 'FinanceiroVerBalancete',
    },
  ],
} satisfies AppModule

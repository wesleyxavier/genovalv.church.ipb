import type { AppModule } from '@/shared/types/module'

export default {
  id: 'financeiro',
  routes: [
    {
      path: '/financeiro',
      name: 'financeiro',
      component: () => import('./views/Resumo.page.vue'),
      meta: { titleKey: 'financeiro.title', acao: 'FinanceiroVerBalancete' },
    },
    {
      path: '/financeiro/balancete',
      name: 'financeiro-balancete',
      component: () => import('./views/Balancete.page.vue'),
      meta: { titleKey: 'financeiro.balancete.title', acao: 'FinanceiroVerBalancete' },
    },
    {
      path: '/financeiro/lancamentos',
      name: 'financeiro-lancamentos',
      component: () => import('./views/Lancamentos.page.vue'),
      meta: { titleKey: 'financeiro.lancamentos.title', acao: 'FinanceiroVerLancamentos' },
    },
    {
      path: '/financeiro/novo',
      name: 'financeiro-novo',
      component: () => import('./views/LancamentoForm.page.vue'),
      meta: { titleKey: 'financeiro.form.title', acao: 'FinanceiroLancar' },
    },
    {
      path: '/financeiro/compromissos',
      name: 'financeiro-compromissos',
      component: () => import('./views/Compromissos.page.vue'),
      meta: { titleKey: 'financeiro.compromissos.title', acao: 'FinanceiroVerLancamentos' },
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

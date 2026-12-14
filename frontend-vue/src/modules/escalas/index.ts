import type { AppModule } from '@/shared/types/module'

export default {
  id: 'escalas',
  routes: [
    {
      path: '/escalas',
      name: 'escalas',
      component: () => import('./views/Escalas.page.vue'),
      meta: { titleKey: 'escalas.title', acao: 'EscalaConsultar' },
    },
    {
      path: '/escalas/imprimir',
      name: 'escalas-imprimir',
      component: () => import('./views/Impressao.page.vue'),
      meta: { titleKey: 'escalas.impressao.title', acao: 'EscalaConsultar' },
    },
    {
      path: '/escalas/ministerios',
      name: 'escalas-ministerios',
      component: () => import('./views/Ministerios.page.vue'),
      meta: { titleKey: 'escalas.ministerios.title', acao: 'VinculoGerenciar' },
    },
    {
      path: '/escalas/novo',
      name: 'culto-novo',
      component: () => import('./views/CultoForm.page.vue'),
      meta: { titleKey: 'escalas.culto.tituloNovo', acao: 'CultoGerenciar' },
    },
    {
      path: '/escalas/:id',
      name: 'culto',
      component: () => import('./views/Culto.page.vue'),
      meta: { titleKey: 'escalas.montar.title', acao: 'EscalaGerenciar' },
    },
    {
      path: '/escalas/:id/editar',
      name: 'culto-editar',
      component: () => import('./views/CultoForm.page.vue'),
      meta: { titleKey: 'escalas.culto.tituloEditar', acao: 'CultoGerenciar' },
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
  // Todos consultam escalas: o pacote fica no aparelho ao abrir com rede.
  sincronizar: {
    acao: 'EscalaConsultar',
    executar: async () => (await import('./deps')).sincronizarEscalas(),
  },
} satisfies AppModule

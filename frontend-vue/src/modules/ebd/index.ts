import type { AppModule } from '@/shared/types/module'

export default {
  id: 'ebd',
  routes: [
    {
      path: '/ebd',
      name: 'ebd',
      component: () => import('./views/Classes.page.vue'),
      meta: { titleKey: 'ebd.title', acao: 'EbdConsultar' },
    },
    {
      path: '/ebd/nova',
      name: 'ebd-nova',
      component: () => import('./views/ClasseForm.page.vue'),
      meta: { titleKey: 'ebd.form.tituloNova', acao: 'EbdGerenciar' },
    },
    {
      path: '/ebd/:id',
      name: 'ebd-classe',
      component: () => import('./views/Classe.page.vue'),
      meta: { titleKey: 'ebd.classe.title', acao: 'EbdConsultar' },
    },
    {
      path: '/ebd/:id/editar',
      name: 'ebd-editar',
      component: () => import('./views/ClasseForm.page.vue'),
      meta: { titleKey: 'ebd.form.tituloEditar', acao: 'EbdGerenciar' },
    },
    {
      path: '/ebd/:id/chamada',
      name: 'ebd-chamada',
      component: () => import('./views/Chamada.page.vue'),
      meta: { titleKey: 'ebd.chamada.title', acao: 'EbdRegistrarChamada' },
    },
    {
      path: '/ebd/:id/folha',
      name: 'ebd-folha',
      component: () => import('./views/Folha.page.vue'),
      meta: { titleKey: 'ebd.folha.title', acao: 'EbdConsultar' },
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
  // Professores abrem a aplicação com rede: as turmas já ficam guardadas para o domingo.
  sincronizar: {
    acao: 'EbdRegistrarChamada',
    executar: async () => (await import('./deps')).sincronizarEbd(),
  },
} satisfies AppModule

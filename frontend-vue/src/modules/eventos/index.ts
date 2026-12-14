import type { AppModule } from '@/shared/types/module'

export default {
  id: 'eventos',
  routes: [
    {
      path: '/eventos',
      name: 'eventos',
      component: () => import('./views/Eventos.page.vue'),
      meta: { titleKey: 'eventos.title', acao: 'EventoConsultar' },
    },
    {
      path: '/eventos/inscricoes',
      name: 'eventos-inscricoes',
      component: () => import('./views/Inscricoes.page.vue'),
      meta: { titleKey: 'eventos.inscricoes.title', acao: 'EventoInscrever' },
    },
    {
      path: '/eventos/novo',
      name: 'evento-novo',
      component: () => import('./views/EventoForm.page.vue'),
      meta: { titleKey: 'eventos.form.tituloNovo', acao: 'EventoGerenciar' },
    },
    {
      path: '/eventos/:id',
      name: 'evento',
      component: () => import('./views/Evento.page.vue'),
      meta: { titleKey: 'eventos.detalhe', acao: 'EventoConsultar' },
    },
    {
      path: '/eventos/:id/editar',
      name: 'evento-editar',
      component: () => import('./views/EventoForm.page.vue'),
      meta: { titleKey: 'eventos.form.tituloEditar', acao: 'EventoGerenciar' },
    },
  ],
  menu: [
    {
      to: '/eventos',
      labelKey: 'eventos.menu',
      descriptionKey: 'eventos.descricao',
      icon: 'event',
      order: 24,
      acao: 'EventoConsultar',
    },
  ],
} satisfies AppModule

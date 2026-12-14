import type { AppModule } from '@/shared/types/module'

export default {
  id: 'comunicados',
  routes: [
    {
      path: '/comunicados',
      name: 'comunicados',
      component: () => import('./views/Comunicados.page.vue'),
      meta: { titleKey: 'comunicados.title', acao: 'ComunicadoConsultar' },
    },
    {
      path: '/comunicados/novo',
      name: 'comunicado-novo',
      component: () => import('./views/ComunicadoForm.page.vue'),
      meta: { titleKey: 'comunicados.form.tituloNovo', acao: 'ComunicadoGerenciar' },
    },
    {
      path: '/comunicados/:id',
      name: 'comunicado',
      component: () => import('./views/Comunicado.page.vue'),
      meta: { titleKey: 'comunicados.detalhe', acao: 'ComunicadoConsultar' },
    },
    {
      path: '/comunicados/:id/editar',
      name: 'comunicado-editar',
      component: () => import('./views/ComunicadoForm.page.vue'),
      meta: { titleKey: 'comunicados.form.tituloEditar', acao: 'ComunicadoGerenciar' },
    },
  ],
  menu: [
    {
      to: '/comunicados',
      labelKey: 'comunicados.menu',
      descriptionKey: 'comunicados.descricao',
      icon: 'megaphone',
      order: 22,
      acao: 'ComunicadoConsultar',
    },
  ],
} satisfies AppModule

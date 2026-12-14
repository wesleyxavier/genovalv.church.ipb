import type { AppModule } from '@/shared/types/module'

export default {
  id: 'celulas',
  routes: [
    {
      path: '/celulas',
      name: 'celulas',
      component: () => import('./views/Celulas.page.vue'),
      meta: { titleKey: 'celulas.title', acao: 'CelulaConsultar' },
    },
    {
      path: '/celulas/nova',
      name: 'celula-nova',
      component: () => import('./views/CelulaForm.page.vue'),
      meta: { titleKey: 'celulas.form.tituloNova', acao: 'CelulaGerenciar' },
    },
    {
      path: '/celulas/:id',
      name: 'celula',
      component: () => import('./views/Celula.page.vue'),
      meta: { titleKey: 'celulas.detalhe.title', acao: 'CelulaConsultar' },
    },
    {
      path: '/celulas/:id/editar',
      name: 'celula-editar',
      component: () => import('./views/CelulaForm.page.vue'),
      meta: { titleKey: 'celulas.form.tituloEditar', acao: 'CelulaGerenciar' },
    },
    {
      path: '/celulas/:id/reuniao',
      name: 'celula-reuniao',
      component: () => import('./views/Reuniao.page.vue'),
      meta: { titleKey: 'celulas.reuniao.title', acao: 'CelulaRegistrarReuniao' },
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

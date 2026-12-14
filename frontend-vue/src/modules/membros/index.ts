import type { AppModule } from '@/shared/types/module'

export default {
  id: 'membros',
  routes: [
    {
      path: '/membros',
      name: 'membros',
      component: () => import('./views/MembrosList.page.vue'),
      meta: { titleKey: 'membros.title', acao: 'MembroListar' },
    },
    {
      path: '/membros/novo',
      name: 'membro-novo',
      component: () => import('./views/MembroForm.page.vue'),
      meta: { titleKey: 'membros.form.tituloNovo', acao: 'MembroEditar' },
    },
    {
      path: '/membros/:id',
      name: 'membro',
      component: () => import('./views/MembroFicha.page.vue'),
      meta: { titleKey: 'membros.ficha.title', acao: 'MembroListar' },
    },
    {
      path: '/membros/:id/editar',
      name: 'membro-editar',
      component: () => import('./views/MembroForm.page.vue'),
      meta: { titleKey: 'membros.form.tituloEditar', acao: 'MembroEditar' },
    },
    {
      path: '/membros/:id/exportacao',
      name: 'membro-exportacao',
      component: () => import('./views/MembroExportacao.page.vue'),
      meta: { titleKey: 'membros.exportacao.title', acao: 'MembroExportarLgpd' },
    },
  ],
  menu: [
    {
      to: '/membros',
      labelKey: 'membros.menu',
      descriptionKey: 'membros.descricao',
      icon: 'users',
      order: 20,
      acao: 'MembroListar',
      ocultaNoEscopo: 'Proprio',
    },
  ],
} satisfies AppModule

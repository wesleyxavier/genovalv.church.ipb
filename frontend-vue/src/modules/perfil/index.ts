import type { AppModule } from '@/shared/types/module'

export default {
  id: 'perfil',
  routes: [
    {
      path: '/perfil',
      name: 'perfil',
      component: () => import('./views/Perfil.page.vue'),
      meta: { titleKey: 'perfil.title', acao: 'PerfilProprio' },
    },
    {
      path: '/perfil/editar',
      name: 'perfil-editar',
      component: () => import('./views/PerfilEditar.page.vue'),
      meta: { titleKey: 'perfil.editar.title', acao: 'PerfilProprio' },
    },
    {
      path: '/perfil/senha',
      name: 'perfil-senha',
      component: () => import('./views/Senha.page.vue'),
      meta: { titleKey: 'perfil.senha.title', acao: 'PerfilProprio' },
    },
  ],
  menu: [
    {
      to: '/perfil',
      labelKey: 'perfil.menu',
      descriptionKey: 'perfil.descricao',
      icon: 'user',
      order: 10,
      acao: 'PerfilProprio',
    },
  ],
} satisfies AppModule

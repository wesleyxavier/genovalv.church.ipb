import type { AppModule } from '@/shared/types/module'

export default {
  id: 'inicio',
  routes: [
    { path: '/', name: 'inicio', component: () => import('./views/Inicio.page.vue'), meta: { titleKey: 'inicio.title' } },
    {
      path: '/aniversariantes',
      name: 'aniversariantes',
      component: () => import('./views/Aniversariantes.page.vue'),
      meta: { titleKey: 'inicio.aniversariantes.title', acao: 'AniversarianteVer' },
    },
  ],
  menu: [{ to: '/', labelKey: 'inicio.menu', icon: 'home', order: 0 }],
} satisfies AppModule

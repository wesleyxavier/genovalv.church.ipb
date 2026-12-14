import type { AppModule } from '@/shared/types/module'

/** Provisório: a fase deste módulo troca o componente e acrescenta rotas. */
export default {
  id: 'membros',
  routes: [
    {
      path: '/membros',
      name: 'membros',
      component: () => import('@/shared/components/organisms/ModuloEmBreve.page.vue'),
      props: { icon: 'users' },
      meta: { titleKey: 'membros.title', acao: 'MembroListar' },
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
    },
  ],
} satisfies AppModule

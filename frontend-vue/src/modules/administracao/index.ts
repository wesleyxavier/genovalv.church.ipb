import type { AppModule } from '@/shared/types/module'

export default {
  id: 'administracao',
  routes: [
    {
      path: '/usuarios',
      name: 'usuarios',
      component: () => import('./views/Usuarios.page.vue'),
      meta: { titleKey: 'administracao.usuarios.title', acao: 'UsuarioGerenciar' },
    },
    {
      path: '/relatorios',
      name: 'relatorios',
      component: () => import('./views/Relatorios.page.vue'),
      meta: { titleKey: 'administracao.relatorios.title', acao: 'RelatorioVer' },
    },
    {
      path: '/auditoria',
      name: 'auditoria',
      component: () => import('./views/Auditoria.page.vue'),
      meta: { titleKey: 'administracao.auditoria.title', acao: 'AuditoriaVer' },
    },
    {
      path: '/configuracoes',
      name: 'configuracoes',
      component: () => import('./views/Configuracoes.page.vue'),
      meta: { titleKey: 'administracao.configuracoes.title' },
    },
  ],
  menu: [
    {
      to: '/usuarios',
      labelKey: 'administracao.usuarios.menu',
      descriptionKey: 'administracao.usuarios.descricao',
      icon: 'shield',
      order: 71,
      acao: 'UsuarioGerenciar',
    },
    {
      to: '/relatorios',
      labelKey: 'administracao.relatorios.menu',
      descriptionKey: 'administracao.relatorios.descricao',
      icon: 'chart',
      order: 72,
      acao: 'RelatorioVer',
    },
    {
      to: '/auditoria',
      labelKey: 'administracao.auditoria.menu',
      descriptionKey: 'administracao.auditoria.descricao',
      icon: 'history',
      order: 74,
      acao: 'AuditoriaVer',
    },
    {
      to: '/configuracoes',
      labelKey: 'administracao.configuracoes.menu',
      descriptionKey: 'administracao.configuracoes.descricao',
      icon: 'settings',
      order: 76,
    },
  ],
} satisfies AppModule

import type { RouteRecordRaw } from 'vue-router'
import type { IconName } from '@/shared/components/atoms/icons'
import type { Acao, Escopo } from '@/shared/session/session'

export interface MenuItem {
  to: string
  labelKey: string
  /** Texto curto do atalho na tela Início. */
  descriptionKey?: string
  icon: IconName
  order: number
  acao?: Acao
  /** Some do menu quando a permissão tem este escopo; a rota continua acessível. */
  ocultaNoEscopo?: Escopo
}

/** Trabalho do módulo ao abrir a aplicação e quando a conexão volta. */
export interface Sincronizador {
  acao: Acao
  executar: () => Promise<unknown>
}

export interface AppModule {
  id: string
  routes: RouteRecordRaw[]
  menu?: MenuItem[]
  sincronizar?: Sincronizador
}

declare module 'vue-router' {
  interface RouteMeta {
    titleKey: string
    /** Permissão exigida; sem ela a rota mostra acesso negado. */
    acao?: Acao
    /** Não exige sessão. */
    public?: boolean
    /** `blank` não usa o AppShell. */
    layout?: 'blank'
  }
}

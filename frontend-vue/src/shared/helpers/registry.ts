import type { RouteRecordRaw } from 'vue-router'
import type { AppModule, MenuItem, Sincronizador } from '@/shared/types/module'

export interface Registry {
  routes: RouteRecordRaw[]
  menu: MenuItem[]
  sincronizadores: Sincronizador[]
  messages: Record<string, unknown>
}

/**
 * Monta rotas, menu e mensagens a partir dos módulos descobertos.
 * `traducoes` é indexado pelo caminho `.../modules/<id>/i18n/pt-BR.json`.
 */
export function montarRegistry(
  modulos: Record<string, { default: AppModule }>,
  traducoes: Record<string, { default: unknown }>,
): Registry {
  const lista = Object.values(modulos).map((m) => m.default)
  const messages = Object.fromEntries(
    Object.entries(traducoes).map(([caminho, m]) => [caminho.split('/').at(-3)!, m.default]),
  )
  return {
    routes: lista.flatMap((m) => m.routes),
    menu: lista.flatMap((m) => m.menu ?? []).sort((a, b) => a.order - b.order),
    sincronizadores: lista.flatMap((m) => m.sincronizar ?? []),
    messages,
  }
}

export function filtrarMenu(
  menu: MenuItem[],
  pode: (acao?: string) => boolean,
  escopo: (acao: string) => string | null = () => null,
): MenuItem[] {
  return menu.filter((item) => {
    if (!pode(item.acao)) return false
    return !item.ocultaNoEscopo || !item.acao || escopo(item.acao) !== item.ocultaNoEscopo
  })
}

/** Navegação inferior do celular: os primeiros itens; o restante fica em "Mais". */
export function itensDaBarraInferior(menu: MenuItem[], limite = 4): MenuItem[] {
  return menu.slice(0, limite)
}

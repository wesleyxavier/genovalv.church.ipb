import { nextTick } from 'vue'
import { type Router, START_LOCATION } from 'vue-router'

/** Atualiza `document.title` e, na troca de página, move o foco para o `<h1>` (PRD §3). */
export function useRouteFocus(router: Router, traduzir: (key: string) => string): void {
  router.afterEach(async (to, from, failure) => {
    if (failure) return
    document.title = `${traduzir(to.meta.titleKey)} · Genova Church`
    // Na carga inicial o foco fica no documento: o skip link é o primeiro focável.
    if (from === START_LOCATION || to.path === from.path) return
    await nextTick()
    const titulo = document.querySelector<HTMLElement>('main h1')
    titulo?.setAttribute('tabindex', '-1')
    titulo?.focus()
  })
}

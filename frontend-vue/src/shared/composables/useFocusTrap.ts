import { nextTick, onBeforeUnmount, type Ref, watch } from 'vue'
import { focaveis } from '@/shared/helpers/dom'

/** Prende o foco no contêiner enquanto ativo, fecha com `Esc` e devolve o foco ao acionador. */
export function useFocusTrap(container: Ref<HTMLElement | null>, ativo: () => boolean, fechar: () => void) {
  let acionador: HTMLElement | null = null

  function aoTeclar(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault()
      fechar()
      return
    }
    if (event.key !== 'Tab' || !container.value) return
    const itens = focaveis(container.value)
    const primeiro = itens[0]
    const ultimo = itens[itens.length - 1]
    if (!primeiro || !ultimo) {
      event.preventDefault()
      return
    }
    const atual = document.activeElement
    const fora = !container.value.contains(atual)
    if (event.shiftKey && (atual === primeiro || atual === container.value || fora)) {
      event.preventDefault()
      ultimo.focus()
    } else if (!event.shiftKey && (atual === ultimo || fora)) {
      event.preventDefault()
      primeiro.focus()
    }
  }

  function desativar() {
    document.removeEventListener('keydown', aoTeclar)
    document.body.classList.remove('overflow-hidden')
    if (acionador?.isConnected) acionador.focus()
    acionador = null
  }

  watch(
    ativo,
    async (aberto, antes) => {
      if (aberto) {
        acionador = document.activeElement as HTMLElement | null
        document.addEventListener('keydown', aoTeclar)
        document.body.classList.add('overflow-hidden')
        await nextTick()
        if (container.value) (focaveis(container.value)[0] ?? container.value).focus()
      } else if (antes) {
        desativar()
      }
    },
    { immediate: true },
  )

  onBeforeUnmount(() => {
    if (ativo()) desativar()
  })
}

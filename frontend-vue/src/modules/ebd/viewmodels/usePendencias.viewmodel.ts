import { ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import type { Tradutor } from '@/shared/types/tradutor'
import { descartar, type EbdDeps, listarPendencias, type Pendencia, reenviar } from '../use-cases/offline'

export interface PendenciasContexto {
  deps: EbdDeps
  tr: Tradutor
  /** Depois de um descarte, a tela relê os dados. */
  aoDescartar?: () => unknown
}

/** Envios que ainda não chegaram ao servidor, com nova tentativa e descarte confirmado. */
export function usePendenciasViewModel({ deps, tr, aoDescartar }: PendenciasContexto) {
  const itens = shallowRef<Pendencia[]>([])
  const enviando = ref(false)
  const descartando = shallowRef<Pendencia | null>(null)

  async function carregar() {
    itens.value = await listarPendencias(deps)
  }

  async function enviar(id?: string) {
    if (enviando.value) return
    enviando.value = true
    await reenviar(deps, id)
    await carregar()
    enviando.value = false
    announce(
      itens.value.length
        ? tr.t('ebd.pendencias.restantes', { total: itens.value.length })
        : tr.t('ebd.pendencias.enviadas'),
    )
  }

  async function confirmarDescarte() {
    const pendencia = descartando.value
    if (!pendencia) return
    await descartar(deps, pendencia)
    descartando.value = null
    await carregar()
    announce(tr.t('ebd.pendencias.descartado'))
    await aoDescartar?.()
  }

  const encerrar = deps.outbox.onChange(() => void carregar())

  return { itens, enviando, descartando, carregar, enviar, confirmarDescarte, encerrar }
}

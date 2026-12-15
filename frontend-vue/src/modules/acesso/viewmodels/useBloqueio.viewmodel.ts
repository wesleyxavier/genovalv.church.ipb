import { ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import type { Tradutor } from '@/shared/types/tradutor'
import { carregarSessao, type SessaoDeps } from '../use-cases/carregar-sessao'

/** Tela de dados locais bloqueados: tenta abrir a sessão de novo. */
export function useBloqueioViewModel(deps: SessaoDeps, tr: Tradutor, aoLiberar: () => unknown) {
  const reconectando = ref(false)

  async function reconectar() {
    if (reconectando.value) return
    reconectando.value = true
    try {
      const status = await carregarSessao(deps)
      if (status === 'ativa' || status === 'anonima') {
        announce(tr.t('acesso.bloqueado.reconectado'))
        await aoLiberar()
      } else {
        announce(tr.t('acesso.bloqueado.semConexao'), 'assertive')
      }
    } finally {
      reconectando.value = false
    }
  }

  return { reconectando, reconectar }
}

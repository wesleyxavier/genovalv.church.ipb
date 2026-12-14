import { ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { mensagemDeErro } from '@/shared/helpers/errors'
import type { Tradutor } from '@/shared/types/tradutor'
import { sair, type SairDeps } from '../use-cases/sair'

export interface LogoutContexto {
  deps: SairDeps
  tr: Tradutor
  aoSair: () => unknown
}

export function useLogoutViewModel({ deps, tr, aoSair }: LogoutContexto) {
  const saindo = ref(false)
  /** Quantidade de itens pendentes que bloqueou a saída. */
  const pendentes = ref<number | null>(null)

  async function executar() {
    if (saindo.value) return
    saindo.value = true
    try {
      const resultado = await sair(deps)
      if (resultado.saiu) {
        pendentes.value = null
        announce(tr.t('acesso.saiu'))
        await aoSair()
      } else {
        pendentes.value = resultado.pendentes
        announce(tr.t('acesso.bloqueio.descricao', { total: resultado.pendentes }), 'assertive')
      }
    } catch (e) {
      const mensagem = mensagemDeErro(e, tr.te)
      announce(tr.t(mensagem.key, mensagem.params), 'assertive')
    } finally {
      saindo.value = false
    }
  }

  function fechar() {
    pendentes.value = null
  }

  return { saindo, pendentes, sair: executar, fechar }
}

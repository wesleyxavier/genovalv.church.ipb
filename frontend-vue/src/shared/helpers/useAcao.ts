import { ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import type { Tradutor } from '@/shared/types/tradutor'
import { errosDeCampo, type Mensagem, mensagemDeErro } from './errors'

/** Estado comum das ações de um ViewModel: uma por vez, com erro anunciado. */
export function useAcao(tr: Tradutor) {
  const erro = shallowRef<Mensagem | null>(null)
  const erros = ref<Record<string, string>>({})
  const ocupado = ref(false)

  async function executar(acao: () => Promise<unknown>): Promise<boolean> {
    if (ocupado.value) return false
    ocupado.value = true
    erro.value = null
    erros.value = {}
    let sucesso = true
    try {
      await acao()
    } catch (e) {
      sucesso = false
      erros.value = errosDeCampo(e, tr.te)
      erro.value = mensagemDeErro(e, tr.te)
      announce(tr.t(erro.value.key, erro.value.params), 'assertive')
    }
    ocupado.value = false
    return sucesso
  }

  /** Erros de validação do formulário: mostra, anuncia o primeiro e diz se há algum. */
  function invalido(novos: Record<string, string>): boolean {
    erros.value = novos
    const primeiro = Object.values(novos)[0]
    if (primeiro) announce(tr.t(primeiro), 'assertive')
    return Boolean(primeiro)
  }

  return { erro, erros, ocupado, executar, invalido }
}

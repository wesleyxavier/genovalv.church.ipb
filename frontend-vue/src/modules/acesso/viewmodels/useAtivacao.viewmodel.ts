import { ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import { ativarConta, type AtivarDeps } from '../use-cases/ativar'

export interface AtivacaoContexto {
  deps: AtivarDeps
  tr: Tradutor
  token: string
  aoEntrar: () => unknown
}

export function useAtivacaoViewModel({ deps, tr, token, aoEntrar }: AtivacaoContexto) {
  /** Itens não enviados da sessão anterior que bloquearam a ativação. */
  const pendentes = ref(0)
  const { erro, ocupado, executar } = useAcao(tr)

  async function ativar() {
    if (!token) return
    pendentes.value = 0
    await executar(async () => {
      const resultado = await ativarConta(deps, token)
      if (resultado.entrou) {
        announce(tr.t('acesso.ativar.sucesso'))
        await aoEntrar()
      } else {
        pendentes.value = resultado.pendentes
        announce(tr.t('acesso.ativar.pendentes', { total: resultado.pendentes }), 'assertive')
      }
    })
  }

  return { erro, ativando: ocupado, pendentes, ativar }
}

import { ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { AuthRepository } from '../repository/auth.repository'

export interface Lembranca {
  get(): string | null
  set(email: string): void
  clear(): void
}

export interface LinkContexto {
  repo: Pick<AuthRepository, 'solicitarLink'>
  tr: Tradutor
  /** Somente a tela de login oferece "Lembrar-me". */
  lembranca?: Lembranca
}

/** Pedido do link de acesso, usado no login e em "Recuperar senha". */
export function useLinkViewModel({ repo, tr, lembranca }: LinkContexto) {
  const email = ref(lembranca?.get() ?? '')
  const lembrar = ref(Boolean(email.value))
  const enviado = ref(false)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  async function enviar() {
    enviado.value = false
    const valor = email.value.trim()
    if (invalido(valor ? {} : { email: 'errors.ERR_EMAIL_INVALIDO' })) return
    if (!(await executar(() => repo.solicitarLink(valor)))) return
    if (lembrar.value) lembranca?.set(valor)
    else lembranca?.clear()
    enviado.value = true
    announce(tr.t('acesso.linkEnviado'))
  }

  return { email, lembrar, enviado, erro, erros, enviando: ocupado, enviar }
}

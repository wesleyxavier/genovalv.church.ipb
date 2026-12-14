import { readonly, ref } from 'vue'

export type Prioridade = 'polite' | 'assertive'

const polite = ref('')
const assertive = ref('')

/** Anuncia para leitores de tela: `polite` para confirmações, `assertive` para erros. */
export function announce(mensagem: string, prioridade: Prioridade = 'polite'): void {
  const alvo = prioridade === 'assertive' ? assertive : polite
  // Limpar antes garante que a mesma mensagem seja anunciada de novo.
  alvo.value = ''
  setTimeout(() => (alvo.value = mensagem), 50)
}

export function useAnnouncer() {
  return { announce, polite: readonly(polite), assertive: readonly(assertive) }
}

import { ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Aniversariante, PainelRepository } from '../repository/painel.repository'

export function useAniversariantesViewModel({ repo, tr }: { repo: PainelRepository; tr: Tradutor }) {
  const mes = ref(0)
  const itens = shallowRef<Aniversariante[]>([])
  const carregando = ref(true)
  const { erro, executar } = useAcao(tr)

  /** Sem `numero`, o servidor devolve o mês atual. */
  async function carregar(numero?: number) {
    carregando.value = true
    itens.value = []
    await executar(async () => {
      const resposta = await repo.aniversariantes(numero)
      mes.value = resposta.mes
      itens.value = resposta.items
      announce(tr.t('inicio.aniversariantes.resultados', { total: resposta.items.length }))
    })
    carregando.value = false
  }

  return { mes, itens, carregando, erro, carregar }
}

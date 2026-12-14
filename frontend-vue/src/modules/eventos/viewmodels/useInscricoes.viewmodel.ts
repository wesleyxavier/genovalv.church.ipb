import { ref, shallowRef } from 'vue'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Evento, EventosRepository } from '../repository/eventos.repository'

export function useInscricoesViewModel({ repo, tr }: { repo: EventosRepository; tr: Tradutor }) {
  const itens = shallowRef<Evento[]>([])
  const total = ref(0)
  const pagina = ref(1)
  const tamanho = ref(20)
  const carregando = ref(true)
  const { erro, executar } = useAcao(tr)

  async function carregar(page = 1) {
    await executar(async () => {
      const resposta = await repo.inscricoes(page)
      itens.value = resposta.items
      total.value = resposta.total
      pagina.value = resposta.page
      tamanho.value = resposta.page_size
    })
    carregando.value = false
  }

  return { itens, total, pagina, tamanho, carregando, erro, carregar }
}

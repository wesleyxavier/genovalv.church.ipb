import { computed, ref, shallowRef } from 'vue'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Comunicado, ComunicadosRepository } from '../repository/comunicados.repository'

export interface ComunicadosContexto {
  repo: ComunicadosRepository
  session: Session
  tr: Tradutor
}

export function useComunicadosViewModel({ repo, session, tr }: ComunicadosContexto) {
  const itens = shallowRef<Comunicado[]>([])
  const total = ref(0)
  const pagina = ref(1)
  const tamanho = ref(20)
  const carregando = ref(true)
  const gerencia = computed(() => session.pode('ComunicadoGerenciar'))
  const { erro, executar } = useAcao(tr)

  async function carregar(page = 1) {
    await executar(async () => {
      const resposta = await repo.listar(page)
      itens.value = resposta.items
      total.value = resposta.total
      pagina.value = resposta.page
      tamanho.value = resposta.page_size
    })
    carregando.value = false
  }

  return { itens, total, pagina, tamanho, carregando, gerencia, erro, carregar }
}

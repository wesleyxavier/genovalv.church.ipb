import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Celula, CelulasRepository } from '../repository/celulas.repository'

export interface CelulasContexto {
  repo: Pick<CelulasRepository, 'listar'>
  session: Session
  tr: Tradutor
}

export function useCelulasViewModel({ repo, session, tr }: CelulasContexto) {
  const celulas = shallowRef<Celula[]>([])
  const carregando = ref(true)
  const mostrarInativas = ref(false)
  const visiveis = computed(() => celulas.value.filter((c) => c.ativa || mostrarInativas.value))
  const temInativas = computed(() => celulas.value.some((c) => !c.ativa))
  const { erro, executar } = useAcao(tr)
  const gerencia = computed(() => session.pode('CelulaGerenciar'))
  const registra = computed(() => session.pode('CelulaRegistrarReuniao'))

  async function carregar() {
    await executar(async () => {
      celulas.value = await repo.listar()
      announce(tr.t('celulas.resultados', { total: visiveis.value.length }))
    })
    carregando.value = false
  }

  return { visiveis, temInativas, mostrarInativas, carregando, erro, gerencia, registra, carregar }
}

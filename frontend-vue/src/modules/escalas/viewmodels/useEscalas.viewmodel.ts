import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Culto, Periodo } from '../repository/escalas.repository'
import { porMinisterio } from '../use-cases/escalas'
import { carregarEscalas, type OfflineDeps } from '../use-cases/offline'

export interface EscalasContexto {
  deps: OfflineDeps
  session: Session
  tr: Tradutor
}

/** Consulta por data, com rede ou com o que está no aparelho. Também usada na impressão. */
export function useEscalasViewModel({ deps, session, tr }: EscalasContexto) {
  const cultos = shallowRef<Culto[]>([])
  const periodo = ref<Periodo>('proximos')
  const sincronizadoEm = ref<string | null>(null)
  const semPacote = ref(false)
  const carregando = ref(true)
  const { erro, executar } = useAcao(tr)

  const grupos = computed(() => cultos.value.map((culto) => ({ ...culto, ministerios: porMinisterio(culto.itens) })))
  /** Sem rede, a escala é somente leitura. */
  const somenteLeitura = computed(() => sincronizadoEm.value !== null || semPacote.value)
  const podeCriar = computed(() => session.pode('CultoGerenciar') && !somenteLeitura.value)
  const podeEscalar = computed(() => session.pode('EscalaGerenciar') && !somenteLeitura.value)
  const podeVincular = computed(() => session.pode('VinculoGerenciar') && !somenteLeitura.value)

  async function carregar() {
    await executar(async () => {
      const escalas = await carregarEscalas(deps, periodo.value)
      semPacote.value = !escalas
      cultos.value = escalas?.cultos ?? []
      sincronizadoEm.value = escalas?.sincronizadoEm ?? null
      if (escalas) announce(tr.t('escalas.resultados', { total: cultos.value.length }))
      else announce(tr.t('escalas.semPacote'), 'assertive')
    })
    carregando.value = false
  }

  async function mostrar(novo: Periodo) {
    periodo.value = novo
    await carregar()
  }

  return {
    grupos,
    periodo,
    sincronizadoEm,
    semPacote,
    somenteLeitura,
    carregando,
    erro,
    podeCriar,
    podeEscalar,
    podeVincular,
    carregar,
    mostrar,
  }
}

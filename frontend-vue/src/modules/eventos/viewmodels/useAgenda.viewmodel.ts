import { computed, ref, shallowRef } from 'vue'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Evento, EventosRepository } from '../repository/eventos.repository'
import { eventosDoDia, grade, somarMes } from '../use-cases/agenda'

export interface AgendaContexto {
  repo: EventosRepository
  session: Session
  tr: Tradutor
  /** Data civil de hoje, `YYYY-MM-DD`. */
  hoje: string
}

export function useAgendaViewModel({ repo, session, tr, hoje }: AgendaContexto) {
  const mes = ref(hoje.slice(0, 7))
  const modo = ref<'mes' | 'lista'>('mes')
  const eventos = shallowRef<Evento[]>([])
  const dia = ref<string | null>(null)
  const carregando = ref(true)
  const gerencia = computed(() => session.pode('EventoGerenciar'))
  const { erro, executar } = useAcao(tr)

  const semanas = computed(() => grade(mes.value))
  /** No calendário, o dia escolhido filtra a lista; na lista, vale o mês inteiro. */
  const visiveis = computed(() =>
    modo.value === 'mes' && dia.value ? eventosDoDia(eventos.value, dia.value) : eventos.value,
  )
  const quantidade = (data: string) => eventosDoDia(eventos.value, data).length

  // Trocas rápidas de mês: só a resposta do último pedido vale.
  let pedido = 0
  async function carregar() {
    const atual = ++pedido
    carregando.value = true
    let resposta: Evento[] = []
    await executar(async () => {
      resposta = await repo.doMes(mes.value)
    })
    if (atual !== pedido) return
    eventos.value = resposta
    carregando.value = false
  }

  function mudarMes(passos: number) {
    mes.value = somarMes(mes.value, passos)
    dia.value = null
    return carregar()
  }

  /** Escolher o mesmo dia outra vez volta a mostrar o mês. */
  function escolher(data: string) {
    dia.value = dia.value === data ? null : data
  }

  return { mes, modo, dia, semanas, visiveis, carregando, gerencia, erro, quantidade, carregar, mudarMes, escolher }
}

import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Evento, EventosRepository } from '../repository/eventos.repository'

export interface EventoContexto {
  id: string
  repo: EventosRepository
  session: Session
  tr: Tradutor
}

export function useEventoViewModel({ id, repo, session, tr }: EventoContexto) {
  const evento = shallowRef<Evento | null>(null)
  const carregando = ref(true)
  const confirmandoCancelamento = ref(false)
  const gerencia = computed(() => session.pode('EventoGerenciar'))
  /** Inscrição somente em evento publicado que ainda não terminou. */
  const aberto = computed(() => evento.value?.estado === 'PUBLICADO' && !evento.value.encerrado)
  const { erro, ocupado, executar } = useAcao(tr)

  async function carregar() {
    await executar(async () => {
      evento.value = await repo.obter(id)
    })
    carregando.value = false
  }

  async function mudar(acao: (id: string) => Promise<unknown>, aviso: string) {
    confirmandoCancelamento.value = false
    await executar(async () => {
      await acao(id)
      evento.value = await repo.obter(id)
      announce(tr.t(aviso))
    })
  }

  const inscrever = () => mudar(repo.inscrever, 'eventos.inscrito')
  const desinscrever = () => mudar(repo.desinscrever, 'eventos.desinscrito')
  const publicar = () => mudar(repo.publicar, 'eventos.publicado')
  const cancelar = () => mudar(repo.cancelar, 'eventos.cancelado')

  return {
    evento,
    carregando,
    confirmandoCancelamento,
    gerencia,
    aberto,
    ocupado,
    erro,
    carregar,
    inscrever,
    desinscrever,
    publicar,
    cancelar,
  }
}

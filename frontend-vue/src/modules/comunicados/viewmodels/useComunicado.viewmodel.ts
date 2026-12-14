import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Comunicado, ComunicadosRepository } from '../repository/comunicados.repository'

export interface ComunicadoContexto {
  id: string
  repo: ComunicadosRepository
  session: Session
  tr: Tradutor
}

export function useComunicadoViewModel({ id, repo, session, tr }: ComunicadoContexto) {
  const comunicado = shallowRef<Comunicado | null>(null)
  const carregando = ref(true)
  const confirmandoRetirada = ref(false)
  const gerencia = computed(() => session.pode('ComunicadoGerenciar'))
  const { erro, ocupado, executar } = useAcao(tr)

  async function carregar() {
    await executar(async () => {
      comunicado.value = await repo.obter(id)
    })
    carregando.value = false
  }

  async function mudar(acao: () => Promise<unknown>, aviso: string) {
    confirmandoRetirada.value = false
    await executar(async () => {
      await acao()
      comunicado.value = await repo.obter(id)
      announce(tr.t(aviso))
    })
  }

  const publicar = () => mudar(() => repo.publicar(id), 'comunicados.publicado')
  const retirar = () => mudar(() => repo.retirar(id), 'comunicados.retirado')

  return { comunicado, carregando, confirmandoRetirada, gerencia, ocupado, erro, carregar, publicar, retirar }
}

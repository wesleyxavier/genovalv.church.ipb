import { ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Convite, MembrosRepository } from '../repository/membros.repository'

export function useConviteViewModel({ repo, tr, id }: { repo: MembrosRepository; tr: Tradutor; id: string }) {
  const convite = ref<Convite | null>(null)
  const { erro, ocupado, executar } = useAcao(tr)

  async function convidar() {
    convite.value = null
    await executar(async () => {
      convite.value = await repo.convidar(id)
      announce(tr.t('membros.convite.criado'))
    })
  }

  return { convite, erro, convidando: ocupado, convidar }
}

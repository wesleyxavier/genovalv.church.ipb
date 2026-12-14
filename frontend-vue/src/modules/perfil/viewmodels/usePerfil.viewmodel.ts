import { ref, shallowRef } from 'vue'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { MeuPerfil, PerfilRepository } from '../repository/perfil.repository'

export function usePerfilViewModel({ repo, tr }: { repo: PerfilRepository; tr: Tradutor }) {
  const perfil = shallowRef<MeuPerfil | null>(null)
  const carregando = ref(true)
  const aba = ref('dados')
  const { erro, executar } = useAcao(tr)

  async function carregar() {
    await executar(async () => {
      perfil.value = await repo.obter()
    })
    carregando.value = false
  }

  return { perfil, carregando, aba, erro, carregar }
}

import { ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Familia, MembrosRepository } from '../repository/membros.repository'
import { destinoDe } from '../use-cases/membros'

export interface FamiliaContexto {
  repo: MembrosRepository
  tr: Tradutor
  id: string
  aoSalvar: () => unknown
}

export function useFamiliaViewModel({ repo, tr, id, aoSalvar }: FamiliaContexto) {
  const familias = shallowRef<Familia[]>([])
  const escolha = ref('')
  const nome = ref('')
  const { erro, erros, ocupado, executar } = useAcao(tr)

  async function carregar(atual: string | null) {
    escolha.value = atual ?? ''
    nome.value = ''
    await executar(async () => {
      familias.value = await repo.familias()
    })
  }

  async function salvar() {
    const sucesso = await executar(() => repo.definirFamilia(id, destinoDe(escolha.value, nome.value)))
    if (!sucesso) return
    announce(tr.t('membros.familia.salva'))
    await aoSalvar()
  }

  return { familias, escolha, nome, erro, erros, salvando: ocupado, carregar, salvar }
}

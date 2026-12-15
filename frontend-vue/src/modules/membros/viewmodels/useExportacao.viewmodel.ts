import { ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Exportacao, MembrosRepository } from '../repository/membros.repository'

export interface ExportacaoContexto {
  repo: MembrosRepository
  tr: Tradutor
  id: string
  imprimir: () => void
}

export function useExportacaoViewModel({ repo, tr, id, imprimir }: ExportacaoContexto) {
  const dados = shallowRef<Exportacao | null>(null)
  const carregando = ref(true)
  const erro = ref<Mensagem | null>(null)

  async function carregar() {
    try {
      dados.value = await repo.exportar(id)
    } catch (e) {
      erro.value = mensagemDeErro(e, tr.te)
      announce(tr.t(erro.value.key, erro.value.params), 'assertive')
    }
    carregando.value = false
  }

  return { dados, carregando, erro, carregar, imprimir }
}

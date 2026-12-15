import { ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Tradutor } from '@/shared/types/tradutor'
import { dataDeHoje } from '../use-cases/chamada'
import { carregarChamada, type EbdDeps, type TurmaCarregada } from '../use-cases/offline'

export interface FolhaContexto {
  deps: EbdDeps
  tr: Tradutor
  classeId: string
  data?: string
}

/** Folha em branco para preencher à mão; funciona com o pacote do aparelho. */
export function useFolhaViewModel({ deps, tr, classeId, data }: FolhaContexto) {
  const dia = data ?? dataDeHoje(deps.agora())
  const turma = shallowRef<TurmaCarregada | null>(null)
  const carregando = ref(true)
  const erro = ref<Mensagem | null>(null)

  async function carregar() {
    try {
      turma.value = await carregarChamada(deps, classeId, dia)
      if (!turma.value) announce(tr.t('ebd.chamada.semPacote'), 'assertive')
    } catch (e) {
      erro.value = mensagemDeErro(e, tr.te)
      announce(tr.t(erro.value.key, erro.value.params), 'assertive')
    }
    carregando.value = false
  }

  return { dia, turma, carregando, erro, carregar }
}

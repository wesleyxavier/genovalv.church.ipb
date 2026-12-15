import { reactive, ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { EscalasRepository } from '../repository/escalas.repository'
import { cultoVazio, validarCulto } from '../use-cases/escalas'

export interface CultoFormContexto {
  repo: Pick<EscalasRepository, 'obter' | 'criarCulto' | 'atualizarCulto' | 'excluirCulto'>
  tr: Tradutor
  /** Ausente no cadastro. */
  cultoId?: string
  /** Depois de salvar: id do culto, ou nada quando foi excluído. */
  aoConcluir: (id?: string) => unknown
}

export function useCultoFormViewModel({ repo, tr, cultoId, aoConcluir }: CultoFormContexto) {
  const form = reactive(cultoVazio())
  const carregando = ref(true)
  const excluindo = ref(false)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  async function carregar() {
    await executar(async () => {
      if (!cultoId) return
      const { titulo, data_culto, horario_inicio, horario_fim } = await repo.obter(cultoId)
      Object.assign(form, { titulo, data_culto, horario_inicio, horario_fim })
    })
    carregando.value = false
  }

  async function salvar() {
    if (invalido(validarCulto(form))) return false
    return executar(async () => {
      let id = cultoId
      if (id) await repo.atualizarCulto(id, { ...form })
      else id = (await repo.criarCulto({ ...form })).id
      announce(tr.t(cultoId ? 'escalas.culto.atualizado' : 'escalas.culto.criado'))
      await aoConcluir(id)
    })
  }

  async function excluir() {
    excluindo.value = false
    await executar(async () => {
      await repo.excluirCulto(cultoId!)
      announce(tr.t('escalas.culto.excluido'))
      await aoConcluir()
    })
  }

  return { form, carregando, excluindo, erro, erros, salvando: ocupado, carregar, salvar, excluir }
}

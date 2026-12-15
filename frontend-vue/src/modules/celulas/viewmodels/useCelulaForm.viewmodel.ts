import { reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Pessoa } from '@/shared/http/pessoas'
import type { Tradutor } from '@/shared/types/tradutor'
import type { CelulasRepository } from '../repository/celulas.repository'
import { celulaVazia, ordenarLideres, validarCelula } from '../use-cases/celulas'

export interface CelulaFormContexto {
  repo: Pick<CelulasRepository, 'obter' | 'criar' | 'atualizar' | 'pessoas'>
  tr: Tradutor
  /** Ausente no cadastro. */
  celulaId?: string
  aoConcluir: (id: string) => unknown
}

export function useCelulaFormViewModel({ repo, tr, celulaId, aoConcluir }: CelulaFormContexto) {
  const form = reactive(celulaVazia())
  const lideres = shallowRef<Pessoa[]>([])
  const carregando = ref(true)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  async function carregar() {
    await executar(async () => {
      lideres.value = ordenarLideres(await repo.pessoas())
      if (!celulaId) return
      const { nome, lider_id, anfitriao_nome, dia_semana, horario, ativa } = await repo.obter(celulaId)
      Object.assign(form, { nome, lider_id, anfitriao_nome, dia_semana, horario, ativa })
    })
    carregando.value = false
  }

  async function salvar() {
    if (invalido(validarCelula(form))) return false
    return executar(async () => {
      let id = celulaId
      if (id) await repo.atualizar(id, { ...form })
      else id = (await repo.criar({ ...form })).id
      announce(tr.t(celulaId ? 'celulas.form.atualizada' : 'celulas.form.criada'))
      await aoConcluir(id)
    })
  }

  return { form, lideres, carregando, erro, erros, salvando: ocupado, carregar, salvar }
}

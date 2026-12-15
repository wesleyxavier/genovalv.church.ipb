import { reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Pessoa } from '@/shared/http/pessoas'
import type { Tradutor } from '@/shared/types/tradutor'
import type { EscalasRepository, Ministerio, Papel, Vinculado } from '../repository/escalas.repository'

export interface MinisteriosContexto {
  repo: Pick<EscalasRepository, 'ministerios' | 'pessoas' | 'vincular' | 'desvincular'>
  tr: Tradutor
}

/** Líderes e equipe de cada ministério. */
export function useMinisteriosViewModel({ repo, tr }: MinisteriosContexto) {
  const ministerios = shallowRef<Ministerio[]>([])
  const pessoas = shallowRef<Pessoa[]>([])
  const form = reactive({ ministerio: '', membro_id: '', papel: 'membros' as Papel })
  const carregando = ref(true)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  async function carregar() {
    await executar(async () => {
      const [lista, membros] = await Promise.all([repo.ministerios(), repo.pessoas()])
      ministerios.value = lista
      pessoas.value = membros
    })
    carregando.value = false
  }

  async function adicionar() {
    const faltando: Record<string, string> = {}
    if (form.ministerio.trim().length < 2) faltando.ministerio = 'errors.ERR_MINISTERIO_INVALIDO'
    if (!form.membro_id) faltando.membro_id = 'errors.ERR_ESCALADO_INVALIDO'
    if (invalido(faltando)) return false
    return executar(async () => {
      await repo.vincular(form.ministerio.trim(), form.papel, form.membro_id)
      ministerios.value = await repo.ministerios()
      announce(tr.t('escalas.ministerios.adicionado'))
      form.membro_id = ''
    })
  }

  async function remover(ministerio: string, papel: Papel, pessoa: Vinculado) {
    await executar(async () => {
      await repo.desvincular(ministerio, papel, pessoa.membro_id)
      ministerios.value = await repo.ministerios()
      announce(tr.t('escalas.ministerios.removido', { nome: pessoa.nome }))
    })
  }

  return { ministerios, pessoas, form, carregando, ocupado, erro, erros, carregar, adicionar, remover }
}

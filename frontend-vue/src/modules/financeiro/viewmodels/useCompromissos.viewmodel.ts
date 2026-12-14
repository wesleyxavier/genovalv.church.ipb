import { computed, reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Compromisso, FinanceiroRepository } from '../repository/financeiro.repository'
import { formCompromisso, paraCompromisso, totalAtivo, validarCompromisso } from '../use-cases/financeiro'

export interface CompromissosContexto {
  repo: Pick<FinanceiroRepository, 'compromissos' | 'salvarCompromisso'>
  session: Session
  tr: Tradutor
  online: () => boolean
}

export function useCompromissosViewModel({ repo, session, tr, online }: CompromissosContexto) {
  const itens = shallowRef<Compromisso[]>([])
  const carregando = ref(true)
  const aberto = ref(false)
  const editando = shallowRef<Compromisso>()
  const form = reactive(formCompromisso())
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)
  const gerencia = computed(() => session.pode('FinanceiroLancar'))
  const total = computed(() => totalAtivo(itens.value))

  async function buscar() {
    itens.value = await repo.compromissos()
  }

  async function carregar() {
    await executar(buscar)
    carregando.value = false
  }

  function abrir(compromisso?: Compromisso) {
    editando.value = compromisso
    Object.assign(form, formCompromisso(compromisso))
    erros.value = {}
    erro.value = null
    aberto.value = true
  }

  async function salvar() {
    if (!online()) return false
    if (invalido(validarCompromisso(form))) return false
    return executar(async () => {
      await repo.salvarCompromisso(paraCompromisso(form), editando.value?.id)
      aberto.value = false
      announce(tr.t('financeiro.compromissos.salvo'))
      await buscar()
    })
  }

  return { itens, total, carregando, aberto, editando, form, ocupado, erro, erros, gerencia, carregar, abrir, salvar }
}

import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Classe } from '../repository/ebd.repository'
import { carregarTurmas, type EbdDeps, type Origem } from '../use-cases/offline'

export interface ClassesContexto {
  deps: EbdDeps
  session: Session
  tr: Tradutor
}

export function useClassesViewModel({ deps, session, tr }: ClassesContexto) {
  const todas = shallowRef<Classe[]>([])
  const origem = ref<Origem>('servidor')
  const carregando = ref(true)
  const semPacote = ref(false)
  const erro = ref<Mensagem | null>(null)
  const mostrarInativas = ref(false)

  const gerencia = computed(() => session.pode('EbdGerenciar'))
  const registra = computed(() => session.pode('EbdRegistrarChamada'))
  const inativas = computed(() => todas.value.filter((c) => !c.ativa).length)
  const classes = computed(() => todas.value.filter((c) => c.ativa || mostrarInativas.value))

  async function carregar() {
    carregando.value = true
    erro.value = null
    semPacote.value = false
    try {
      const turmas = await carregarTurmas(deps)
      if (turmas) {
        todas.value = turmas.classes
        origem.value = turmas.origem
        announce(tr.t('ebd.classes.resultados', { total: classes.value.length }))
      } else {
        semPacote.value = true
        announce(tr.t('ebd.classes.semPacote'), 'assertive')
      }
    } catch (e) {
      erro.value = mensagemDeErro(e, tr.te)
      announce(tr.t(erro.value.key, erro.value.params), 'assertive')
    }
    carregando.value = false
  }

  return { classes, origem, carregando, semPacote, erro, mostrarInativas, inativas, gerencia, registra, carregar }
}

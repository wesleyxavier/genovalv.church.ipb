import { computed, ref, shallowRef, watch } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { AcaoSituacao, Ficha, MembrosRepository } from '../repository/membros.repository'
import { acoesDisponiveis, fichaCompleta } from '../use-cases/membros'

export interface FichaContexto {
  repo: MembrosRepository
  session: Session
  tr: Tradutor
  id: string
}

export function useMembroFichaViewModel({ repo, session, tr, id }: FichaContexto) {
  const ficha = shallowRef<Ficha | null>(null)
  const carregando = ref(true)
  const erro = ref<Mensagem | null>(null)
  const aba = ref('dados')
  /** Ação aguardando confirmação no diálogo. */
  const pendente = ref<AcaoSituacao | null>(null)
  const ciente = ref(false)
  const enviando = ref(false)

  const completa = computed(() => (ficha.value && fichaCompleta(ficha.value) ? ficha.value : null))
  const acoes = computed(() => (ficha.value ? acoesDisponiveis(session, ficha.value) : null))
  /** A anonimização é irreversível e exige a caixa marcada. */
  const podeConfirmar = computed(() => pendente.value !== 'anonimizacao' || ciente.value)

  watch(pendente, () => (ciente.value = false))

  function falhar(e: unknown) {
    erro.value = mensagemDeErro(e, tr.te)
    announce(tr.t(erro.value.key, erro.value.params), 'assertive')
  }

  async function carregar() {
    erro.value = null
    try {
      ficha.value = await repo.obter(id)
    } catch (e) {
      falhar(e)
    }
    carregando.value = false
  }

  async function confirmar() {
    const acao = pendente.value
    if (!acao || !podeConfirmar.value || enviando.value) return
    enviando.value = true
    erro.value = null
    try {
      await repo.alterarSituacao(id, acao)
      announce(tr.t(`membros.confirmacao.${acao}.sucesso`))
      pendente.value = null
      await carregar()
    } catch (e) {
      pendente.value = null
      falhar(e)
    }
    enviando.value = false
  }

  return { ficha, completa, acoes, carregando, erro, aba, pendente, ciente, podeConfirmar, enviando, carregar, confirmar }
}

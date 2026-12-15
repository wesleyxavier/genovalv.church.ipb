import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Balancete, Fechamento, FinanceiroRepository } from '../repository/financeiro.repository'
import { competenciaDe, formatarCompetencia } from '../use-cases/financeiro'

export interface BalanceteContexto {
  repo: Pick<FinanceiroRepository, 'balancete' | 'fechamentos' | 'fechar'>
  session: Session
  tr: Tradutor
  competenciaInicial?: string
  agora: () => Date
  online: () => boolean
  imprimir: () => void
}

export function useBalanceteViewModel(ctx: BalanceteContexto) {
  const { repo, session, tr, online } = ctx
  const mesAtual = competenciaDe(ctx.agora())
  const competencia = ref(ctx.competenciaInicial || mesAtual)
  const balancete = shallowRef<Balancete | null>(null)
  const fechamentos = shallowRef<Fechamento[]>([])
  const carregando = ref(true)
  const confirmando = ref(false)
  const { erro, ocupado, executar } = useAcao(tr)
  const podeFechar = computed(() => {
    const atual = balancete.value
    if (!atual || atual.fechamento || atual.competencia > mesAtual) return false
    return session.pode('FinanceiroFecharMes')
  })

  /** Mês trocado durante a leitura é relido: nunca se fecha um mês diferente do mostrado. */
  async function buscar() {
    let mes: string
    do {
      mes = competencia.value
      const [atual, historico] = await Promise.all([repo.balancete(mes), repo.fechamentos()])
      balancete.value = mes === competencia.value ? atual : null
      fechamentos.value = historico
    } while (mes !== competencia.value)
  }

  async function carregar() {
    await executar(buscar)
    carregando.value = false
  }

  async function mudarMes(mes: string) {
    competencia.value = mes || mesAtual
    balancete.value = null
    await carregar()
  }

  async function fechar() {
    const mes = balancete.value?.competencia
    if (!mes || !online()) return
    confirmando.value = false
    await executar(async () => {
      await repo.fechar(mes)
      announce(tr.t('financeiro.balancete.fechado', { mes: formatarCompetencia(mes) }))
      await buscar()
    })
  }

  return {
    mesAtual,
    competencia,
    balancete,
    fechamentos,
    carregando,
    ocupado,
    erro,
    confirmando,
    podeFechar,
    carregar,
    mudarMes,
    fechar,
    imprimir: ctx.imprimir,
  }
}

import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { formatarCentavos } from '@/shared/helpers/format'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Balancete, FinanceiroRepository, OfertaPendente } from '../repository/financeiro.repository'
import { competenciaDe } from '../use-cases/financeiro'

export interface ResumoContexto {
  repo: Pick<FinanceiroRepository, 'balancete' | 'ofertas' | 'confirmarOferta'>
  session: Session
  tr: Tradutor
  agora: () => Date
  online: () => boolean
}

/** Visão geral do mês e confirmação das ofertas da EBD. */
export function useResumoViewModel({ repo, session, tr, agora, online }: ResumoContexto) {
  const mesAtual = competenciaDe(agora())
  const competencia = ref(mesAtual)
  const resumo = shallowRef<Balancete | null>(null)
  const ofertas = shallowRef<OfertaPendente[]>([])
  const confirmando = shallowRef<OfertaPendente | null>(null)
  const carregando = ref(true)
  const { erro, ocupado, executar } = useAcao(tr)
  const lanca = computed(() => session.pode('FinanceiroLancar'))
  const confirma = computed(() => session.pode('FinanceiroConfirmarOferta'))
  const veLancamentos = computed(() => session.pode('FinanceiroVerLancamentos'))

  /** Mês trocado durante a leitura é relido: a tela nunca mostra um mês com o filtro em outro. */
  async function buscar() {
    let mes: string
    do {
      mes = competencia.value
      const [balancete, pendentes] = await Promise.all([
        repo.balancete(mes),
        confirma.value ? repo.ofertas() : Promise.resolve([]),
      ])
      resumo.value = balancete
      ofertas.value = pendentes
    } while (mes !== competencia.value)
  }

  async function carregar() {
    await executar(buscar)
    carregando.value = false
  }

  async function mudarMes(mes: string) {
    competencia.value = mes || mesAtual
    resumo.value = null
    await carregar()
  }

  async function confirmar() {
    const oferta = confirmando.value
    if (!oferta || !online()) return
    confirmando.value = null
    let confirmada = false
    const ok = await executar(async () => {
      await repo.confirmarOferta(oferta.id, oferta.valor_centavos)
      confirmada = true
      announce(tr.t('financeiro.ofertas.confirmada', { valor: formatarCentavos(oferta.valor_centavos) }))
      await buscar()
    })
    // Recusa (já confirmada, valor alterado): relê a lista sem apagar a mensagem.
    if (!ok && !confirmada) {
      const mensagem = erro.value
      await executar(buscar)
      erro.value ??= mensagem
    }
  }

  return {
    mesAtual,
    competencia,
    resumo,
    ofertas,
    confirmando,
    carregando,
    ocupado,
    erro,
    lanca,
    confirma,
    veLancamentos,
    carregar,
    mudarMes,
    confirmar,
  }
}

import { computed, reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { FinanceiroRepository, Fundo, Lancamento } from '../repository/financeiro.repository'
import { chavePorConteudo, competenciaDe } from '../use-cases/financeiro'

export interface LancamentosContexto {
  repo: Pick<FinanceiroRepository, 'fundos' | 'lancamentos' | 'estornar' | 'urlComprovante'>
  session: Session
  tr: Tradutor
  agora: () => Date
  online: () => boolean
  gerarChave: () => string
  baixar: (url: string) => void
}

export function useLancamentosViewModel(ctx: LancamentosContexto) {
  const { repo, session, tr, online } = ctx
  const mesAtual = competenciaDe(ctx.agora())
  const filtro = reactive({ competencia: mesAtual, fundo_id: '', tipo: '', page: 1 })
  const fundos = shallowRef<Fundo[]>([])
  const itens = shallowRef<Lancamento[]>([])
  const total = ref(0)
  const tamanho = ref(20)
  const carregando = ref(true)
  const estornando = shallowRef<Lancamento | null>(null)
  const justificativa = ref('')
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)
  const lanca = computed(() => session.pode('FinanceiroLancar'))
  const chave = chavePorConteudo(ctx.gerarChave)

  /** Filtro trocado durante a leitura é relido antes de mostrar. */
  async function buscar() {
    let pedido: string
    let pagina: Awaited<ReturnType<typeof repo.lancamentos>>
    do {
      pedido = JSON.stringify(filtro)
      pagina = await repo.lancamentos({ ...filtro })
    } while (pedido !== JSON.stringify(filtro))
    itens.value = pagina.items
    total.value = pagina.total
    tamanho.value = pagina.page_size
    announce(tr.t('financeiro.lancamentos.resultados', { total: pagina.total }))
  }

  async function carregar() {
    await executar(async () => {
      fundos.value = await repo.fundos()
      await buscar()
    })
    carregando.value = false
  }

  async function filtrar(campo: 'competencia' | 'fundo_id' | 'tipo', valor: string) {
    filtro[campo] = campo === 'competencia' && !valor ? mesAtual : valor
    filtro.page = 1
    await executar(buscar)
  }

  async function paginar(page: number) {
    filtro.page = page
    await executar(buscar)
  }

  function abrirEstorno(lancamento: Lancamento | null) {
    estornando.value = lancamento
    justificativa.value = ''
    erros.value = {}
    erro.value = null
  }

  async function estornar() {
    const alvo = estornando.value
    if (!alvo || !online()) return false
    const texto = justificativa.value.trim()
    if (invalido(texto.length < 3 ? { justificativa: 'errors.ERR_JUSTIFICATIVA_OBRIGATORIA' } : {})) return false
    return executar(async () => {
      await repo.estornar(alvo.id, texto, chave([alvo.id, texto]))
      estornando.value = null
      announce(tr.t('financeiro.lancamentos.estornado'))
      await buscar()
    })
  }

  async function comprovante(lancamento: Lancamento) {
    if (!online()) return
    await executar(async () => ctx.baixar((await repo.urlComprovante(lancamento.id)).url))
  }

  return {
    mesAtual,
    filtro,
    fundos,
    itens,
    total,
    tamanho,
    carregando,
    ocupado,
    erro,
    erros,
    lanca,
    estornando,
    justificativa,
    carregar,
    filtrar,
    paginar,
    abrirEstorno,
    estornar,
    comprovante,
  }
}

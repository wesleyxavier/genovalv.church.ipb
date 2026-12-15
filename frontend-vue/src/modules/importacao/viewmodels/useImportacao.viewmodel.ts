import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import type { Mensagem } from '@/shared/helpers/errors'
import { dataDeHoje } from '@/shared/helpers/format'
import { useAcao } from '@/shared/helpers/useAcao'
import { ApiError } from '@/shared/http/apiError'
import type { Tradutor } from '@/shared/types/tradutor'
import type { ImportacaoRepository } from '../repository/importacao.repository'
import { dividir, enviarLotes, type LoteEnviado, type Retomada } from '../use-cases/enviar'
import type { Analise, Conferencia, Pedido, Tipo } from '../use-cases/tipos'

export interface ImportacaoContexto {
  repo: ImportacaoRepository
  tr: Tradutor
  pode: (acao: string) => boolean
  /** Executa no Web Worker. */
  analisar: (pedido: Pedido) => Promise<Analise>
  retomada: Retomada
  gerarId: () => string
  agora: () => Date
  online: () => boolean
}

export interface Recusa {
  linha: number
  codigo: string
}

/** Linhas apontadas pelo servidor num lote recusado. */
export function recusas(erro: unknown): Recusa[] {
  if (!(erro instanceof ApiError)) return []
  const campos = erro.fields.map((f) => ({ linha: Number(f.params?.linha), codigo: f.code }))
  if (campos.length) return campos
  return erro.params.linha ? [{ linha: Number(erro.params.linha), codigo: erro.code }] : []
}

export function useImportacaoViewModel(ctx: ImportacaoContexto) {
  const { repo, tr } = ctx
  const tipos: Tipo[] = [
    ...(ctx.pode('ImportarMembros') ? (['MEMBROS'] as const) : []),
    ...(ctx.pode('ImportarSaldos') ? (['SALDOS'] as const) : []),
  ]
  const passo = ref<1 | 2 | 3>(1)
  const tipo = ref<Tipo>(tipos[0] ?? 'MEMBROS')
  const arquivo = shallowRef<File | null>(null)
  const analisando = ref(false)
  const erroArquivo = shallowRef<Mensagem | null>(null)
  const conferencia = shallowRef<Conferencia | null>(null)
  const retomando = ref(false)
  const enviados = shallowRef<LoteEnviado[]>([])
  const concluido = ref(false)
  const recusadas = shallowRef<Recusa[]>([])
  const { erro, ocupado, executar } = useAcao(tr)

  const totalDeLotes = computed(() => dividir(conferencia.value?.registros ?? []).length)
  const totais = computed(() => ({
    inseridos: enviados.value.reduce((n, l) => n + l.inseridos, 0),
    ignorados: enviados.value.reduce((n, l) => n + l.ignorados, 0),
  }))

  function falharArquivo(codigo: string, params: Record<string, unknown> = {}) {
    const key = `errors.${codigo}`
    erroArquivo.value = { key, params }
    announce(tr.t(key, params), 'assertive')
  }

  function escolherArquivo(novo: File | null) {
    arquivo.value = novo
    erroArquivo.value = null
    if (novo) announce(tr.t('importacao.arquivo.escolhido', { nome: novo.name }))
  }

  function escolherTipo(novo: Tipo) {
    tipo.value = novo
    erroArquivo.value = null
  }

  /** Passo 1 para 2: lê o arquivo no navegador; nada é enviado. */
  async function conferir() {
    const escolhido = arquivo.value
    if (!escolhido) return falharArquivo('ERR_ARQUIVO_AUSENTE')
    if (analisando.value) return
    analisando.value = true
    erroArquivo.value = null
    announce(tr.t('importacao.arquivo.analisando'))
    try {
      const fundos = tipo.value === 'SALDOS' ? await repo.fundos() : []
      const analise = await ctx.analisar({
        arquivo: escolhido,
        tipo: tipo.value,
        contexto: { hoje: dataDeHoje(ctx.agora()), fundos },
      })
      if (analise.ok) {
        conferencia.value = analise.conferencia
        retomando.value = ctx.retomada.ler(analise.conferencia.hash) !== null
        passo.value = 2
        announce(
          tr.t('importacao.conferencia.resumo', {
            validas: analise.conferencia.registros.length,
            rejeitadas: analise.conferencia.rejeitadas.length,
          }),
        )
      } else {
        falharArquivo(analise.codigo, analise.params)
      }
    } catch (e) {
      falharArquivo(e instanceof ApiError && e.offline ? 'ERR_OFFLINE' : 'ERR_ARQUIVO_ILEGIVEL')
    }
    analisando.value = false
  }

  /** Volta ao passo 1 sem perder o arquivo escolhido. */
  function voltar() {
    passo.value = 1
    conferencia.value = null
  }

  function reiniciar() {
    voltar()
    arquivo.value = null
    erroArquivo.value = null
    erro.value = null
    enviados.value = []
    recusadas.value = []
    concluido.value = false
  }

  /** Envia ou retoma a partir do primeiro lote ainda não aceito. */
  async function importar() {
    const atual = conferencia.value
    if (!atual?.registros.length || concluido.value || !ctx.online()) return
    passo.value = 3
    await executar(async () => {
      recusadas.value = []
      try {
        await enviarLotes(atual, {
          repo,
          retomada: ctx.retomada,
          gerarId: ctx.gerarId,
          enviados: enviados.value,
          aoEnviar: (lote) => {
            enviados.value = [...enviados.value, lote]
            announce(tr.t('importacao.envio.progresso', { feitos: lote.lote_seq, total: totalDeLotes.value }))
          },
        })
      } catch (e) {
        recusadas.value = recusas(e)
        throw e
      }
      concluido.value = true
      announce(tr.t('importacao.envio.concluido', { ...totais.value }))
    })
  }

  return {
    tipos,
    passo,
    tipo,
    arquivo,
    analisando,
    erroArquivo,
    conferencia,
    retomando,
    enviados,
    totalDeLotes,
    totais,
    concluido,
    recusadas,
    enviando: ocupado,
    erro,
    escolherTipo,
    escolherArquivo,
    conferir,
    voltar,
    reiniciar,
    importar,
  }
}

import { reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Pessoa } from '@/shared/http/pessoas'
import type { Tradutor } from '@/shared/types/tradutor'
import type { FinanceiroRepository, Fundo } from '../repository/financeiro.repository'
import {
  anexarComprovante,
  chavePorConteudo,
  competenciaDe,
  lancamentoVazio,
  paraNovoLancamento,
  validarArquivo,
  validarLancamento,
} from '../use-cases/financeiro'

export interface LancamentoFormContexto {
  repo: Pick<FinanceiroRepository, 'fundos' | 'contribuintes' | 'lancar' | 'urlUpload' | 'enviarArquivo'>
  tr: Tradutor
  tipo?: string
  agora: () => Date
  online: () => boolean
  gerarChave: () => string
  aoConcluir: () => unknown
}

export function useLancamentoFormViewModel(ctx: LancamentoFormContexto) {
  const { repo, tr, online } = ctx
  const mesAtual = competenciaDe(ctx.agora())
  const form = reactive(lancamentoVazio(ctx.tipo === 'SAIDA' ? 'SAIDA' : 'ENTRADA', mesAtual))
  const fundos = shallowRef<Fundo[]>([])
  const pessoas = shallowRef<Pessoa[]>([])
  const arquivo = shallowRef<Blob | null>(null)
  const carregando = ref(true)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)
  const chave = chavePorConteudo(ctx.gerarChave)
  // Arquivo já enviado não sobe de novo numa segunda tentativa.
  let enviado: { arquivo: Blob; anexo: Awaited<ReturnType<typeof anexarComprovante>> } | null = null

  async function carregar() {
    await executar(async () => {
      const [lista, membros] = await Promise.all([repo.fundos(), repo.contribuintes()])
      fundos.value = lista
      pessoas.value = membros
      form.fundo_id = lista.find((f) => f.codigo === 'GERAL')?.id ?? ''
    })
    carregando.value = false
  }

  function escolherArquivo(novo: Blob | null) {
    arquivo.value = novo
    const problema = validarArquivo(novo)
    erros.value = problema ? { comprovante: problema } : {}
    if (problema) announce(tr.t(problema), 'assertive')
  }

  async function salvar() {
    if (!online()) return false
    if (invalido(validarLancamento(form, arquivo.value, mesAtual))) return false
    return executar(async () => {
      const escolhido = arquivo.value
      let anexo = {}
      if (escolhido) {
        if (enviado?.arquivo !== escolhido) {
          enviado = { arquivo: escolhido, anexo: await anexarComprovante(repo, escolhido) }
        }
        anexo = enviado.anexo
      }
      const dados = { ...paraNovoLancamento(form), ...anexo }
      await repo.lancar(dados, chave(dados))
      announce(tr.t('financeiro.form.salvo'))
      await ctx.aoConcluir()
    })
  }

  return {
    mesAtual,
    form,
    fundos,
    pessoas,
    carregando,
    salvando: ocupado,
    erro,
    erros,
    carregar,
    escolherArquivo,
    salvar,
  }
}

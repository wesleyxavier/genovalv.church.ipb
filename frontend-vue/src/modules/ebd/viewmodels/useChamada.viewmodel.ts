import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import { ApiError } from '@/shared/http/apiError'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Aluno, Chamada, Classe } from '../repository/ebd.repository'
import {
  type Campo,
  centavosParaTexto,
  contarPresentes,
  dataDeHoje,
  definirValor,
  marcarPresenca,
  paraCentavos,
  presenteEm,
} from '../use-cases/chamada'
import { carregarChamada, type EbdDeps, listarPendencias, type Origem, salvarChamada } from '../use-cases/offline'

/** `nova`: nada gravado; `enviada`: no servidor; `pendente` e `falhou`: no aparelho. */
export type Estado = 'nova' | 'enviada' | 'pendente' | 'falhou'

export interface ChamadaContexto {
  deps: EbdDeps
  tr: Tradutor
  classeId: string
  dataInicial?: string
}

export function useChamadaViewModel({ deps, tr, classeId, dataInicial }: ChamadaContexto) {
  const hoje = dataDeHoje(deps.agora())
  const data = ref(dataInicial && dataInicial <= hoje ? dataInicial : hoje)
  const classe = shallowRef<Classe | null>(null)
  const alunos = shallowRef<Aluno[]>([])
  const chamada = shallowRef<Chamada | null>(null)
  const origem = ref<Origem>('servidor')
  const estado = ref<Estado>('nova')
  const alterada = ref(false)
  const carregando = ref(true)
  const salvando = ref(false)
  const semPacote = ref(false)
  const erro = ref<Mensagem | null>(null)
  const avisos = ref<string[]>([])
  const ofertaTexto = ref('')
  const ofertaInvalida = ref(false)

  const presentes = computed(() => (chamada.value ? contarPresentes(chamada.value, alunos.value) : 0))
  const ofertaConfirmada = computed(() => chamada.value?.oferta_status === 'CONFIRMADA')

  function falha(e: unknown) {
    erro.value = mensagemDeErro(e, tr.te)
    announce(tr.t(erro.value.key, erro.value.params), 'assertive')
  }

  /** Situação do envio desta data, pela fila do aparelho. */
  async function situacaoDaFila(): Promise<Estado | null> {
    const itens = (await listarPendencias(deps)).filter((p) => p.classeId === classeId && p.data === data.value)
    if (!itens.length) return null
    return itens.some((p) => p.status === 'pendente') ? 'pendente' : 'falhou'
  }

  // Só a carga mais recente é aplicada.
  let ultima = 0

  async function carregar() {
    const carga = ++ultima
    carregando.value = true
    erro.value = null
    semPacote.value = false
    avisos.value = []
    ofertaInvalida.value = false
    try {
      const turma = await carregarChamada(deps, classeId, data.value)
      const fila = await situacaoDaFila()
      if (carga !== ultima) return
      if (!turma) {
        semPacote.value = true
        chamada.value = null
        announce(tr.t('ebd.chamada.semPacote'), 'assertive')
      } else {
        classe.value = turma.classe
        alunos.value = turma.alunos
        chamada.value = turma.chamada
        origem.value = turma.origem
        ofertaTexto.value = centavosParaTexto(turma.chamada.oferta_centavos.valor)
        estado.value = fila ?? (turma.chamada.registrada ? 'enviada' : 'nova')
        alterada.value = false
      }
    } catch (e) {
      if (carga !== ultima) return
      chamada.value = null
      falha(e)
    }
    carregando.value = false
  }

  function mudarData(nova: string) {
    if (!nova || nova > hoje || nova === data.value) return
    data.value = nova
    void carregar()
  }

  function mudou(nova: Chamada) {
    if (nova === chamada.value) return
    chamada.value = nova
    alterada.value = true
  }

  const presente = (membroId: string) => !!chamada.value && presenteEm(chamada.value, membroId)

  function alternar(membroId: string) {
    if (chamada.value) mudou(marcarPresenca(chamada.value, membroId, !presente(membroId), deps.agora()))
  }

  function marcarTodos() {
    let nova = chamada.value
    if (!nova) return
    for (const { membro_id } of alunos.value) {
      if (!presenteEm(nova, membro_id)) nova = marcarPresenca(nova, membro_id, true, deps.agora())
    }
    mudou(nova)
    announce(tr.t('ebd.chamada.contagem', { presentes: alunos.value.length, total: alunos.value.length }))
  }

  function definir(campo: Campo, valor: number) {
    if (chamada.value) mudou(definirValor(chamada.value, campo, valor, deps.agora()))
  }

  function digitarOferta(texto: string) {
    ofertaTexto.value = texto
    const centavos = paraCentavos(texto)
    ofertaInvalida.value = centavos === null
    if (centavos !== null) definir('oferta_centavos', centavos)
  }

  async function salvar() {
    const atual = chamada.value
    if (!atual || salvando.value) return
    if (ofertaInvalida.value) {
      announce(tr.t('ebd.chamada.ofertaInvalida'), 'assertive')
      return
    }
    salvando.value = true
    erro.value = null
    avisos.value = []
    try {
      const resultado = await salvarChamada(deps, atual, alunos.value)
      if (resultado.situacao === 'recusada') {
        falha(new ApiError(resultado.codigo, 422))
      } else {
        alterada.value = false
        estado.value = resultado.situacao
        if (resultado.situacao === 'enviada') {
          const turma = await carregarChamada(deps, classeId, data.value)
          if (turma) {
            chamada.value = turma.chamada
            ofertaTexto.value = centavosParaTexto(turma.chamada.oferta_centavos.valor)
          }
          avisos.value = resultado.avisos.map((a) => `ebd.avisos.${a}`)
        }
        announce(tr.t(`ebd.chamada.salva.${resultado.situacao}`))
        for (const aviso of avisos.value) announce(tr.t(aviso), 'assertive')
      }
    } catch (e) {
      falha(e)
    }
    salvando.value = false
  }

  /** Envio em segundo plano: atualiza a situação e, ao concluir, os valores do servidor. */
  async function acompanharFila() {
    if (salvando.value || carregando.value || !chamada.value) return
    const fila = await situacaoDaFila()
    if (fila) {
      estado.value = fila
    } else if (estado.value === 'pendente' || estado.value === 'falhou') {
      if (alterada.value) estado.value = 'enviada'
      else await carregar()
    }
  }

  const encerrar = deps.outbox.onChange(() => void acompanharFila())

  return {
    hoje,
    data,
    classe,
    alunos,
    chamada,
    origem,
    estado,
    alterada,
    carregando,
    salvando,
    semPacote,
    erro,
    avisos,
    ofertaTexto,
    ofertaInvalida,
    ofertaConfirmada,
    presentes,
    presente,
    carregar,
    mudarData,
    alternar,
    marcarTodos,
    definir,
    digitarOferta,
    salvar,
    encerrar,
  }
}

import { computed, reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Candidato, Culto, EscalasRepository, ItemEscala, Ministerio } from '../repository/escalas.repository'
import { itemVazio, porMinisterio, separarCandidatos, validarItem } from '../use-cases/escalas'

export interface CultoContexto {
  repo: EscalasRepository
  session: Session
  tr: Tradutor
  cultoId: string
}

/** Montagem da escala de um culto: escalar, confirmar, substituir e remover. */
export function useCultoViewModel({ repo, session, tr, cultoId }: CultoContexto) {
  const culto = shallowRef<Culto | null>(null)
  const ministerios = shallowRef<Ministerio[]>([])
  const candidatos = shallowRef<Candidato[]>([])
  const form = reactive(itemVazio())
  const carregando = ref(true)
  /** Item aberto no diálogo de substituição, com as pessoas do ministério dele. */
  const substituindo = shallowRef<ItemEscala | null>(null)
  const substitutos = shallowRef<Candidato[]>([])
  const substituto = ref('')
  const removendo = shallowRef<ItemEscala | null>(null)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  const global = computed(() => session.escopo('EscalaGerenciar') === 'Global')
  const grupos = computed(() => porMinisterio(culto.value?.itens ?? []))
  const opcoes = computed(() => separarCandidatos(candidatos.value))
  const opcoesSubstituto = computed(() =>
    separarCandidatos(substitutos.value.filter((c) => c.membro_id !== substituindo.value?.membro_id)),
  )
  const semMinisterio = computed(() => !global.value && !ministerios.value.length && !carregando.value)

  /** O líder age somente nos ministérios que lidera (o servidor é a autoridade). */
  function gere(ministerio: string) {
    return global.value || ministerios.value.some((m) => m.nome.toLowerCase() === ministerio.toLowerCase())
  }

  async function buscarCandidatos() {
    const ministerio = form.ministerio.trim()
    candidatos.value = ministerio.length < 2 ? [] : await repo.candidatos(cultoId, ministerio)
  }

  async function carregar() {
    await executar(async () => {
      const [dados, lista] = await Promise.all([repo.obter(cultoId), repo.ministerios()])
      culto.value = dados
      ministerios.value = lista
      // Quem lidera um só ministério não precisa escolher.
      if (!global.value && lista.length === 1) form.ministerio = lista[0]!.nome
      await buscarCandidatos()
    })
    carregando.value = false
  }

  async function escolherMinisterio(nome: string) {
    form.ministerio = nome
    form.membro_id = ''
    await executar(buscarCandidatos)
  }

  /** Aplica a mudança e relê o culto e quem está livre. */
  function alterar(mutacao: () => Promise<unknown>, mensagem: string) {
    return executar(async () => {
      await mutacao()
      culto.value = await repo.obter(cultoId)
      await buscarCandidatos()
      announce(mensagem)
    })
  }

  async function escalar() {
    if (invalido(validarItem(form))) return false
    const nome = candidatos.value.find((c) => c.membro_id === form.membro_id)?.nome ?? ''
    const salvo = await alterar(() => repo.escalar(cultoId, { ...form }), tr.t('escalas.escalado', { nome }))
    if (salvo) Object.assign(form, { funcao: '', membro_id: '' })
    return salvo
  }

  async function confirmar(item: ItemEscala) {
    const confirmado = !item.confirmado
    await alterar(
      () => repo.alterarItem(item.id, { confirmado }),
      tr.t(confirmado ? 'escalas.confirmou' : 'escalas.desconfirmou', { nome: item.nome }),
    )
  }

  async function abrirSubstituicao(item: ItemEscala) {
    substituto.value = ''
    substitutos.value = []
    substituindo.value = item
    await executar(async () => {
      substitutos.value = await repo.candidatos(cultoId, item.ministerio)
    })
  }

  async function substituir() {
    const item = substituindo.value
    if (!item || !substituto.value) return
    const trocou = await alterar(() => repo.substituir(item.id, substituto.value), tr.t('escalas.substituido'))
    // Na recusa, o diálogo continua aberto com a explicação.
    if (trocou) substituindo.value = null
  }

  async function remover() {
    const item = removendo.value
    if (!item) return
    removendo.value = null
    await alterar(() => repo.remover(item.id), tr.t('escalas.removido', { nome: item.nome }))
  }

  return {
    culto,
    grupos,
    ministerios,
    form,
    opcoes,
    global,
    semMinisterio,
    carregando,
    ocupado,
    erro,
    erros,
    substituindo,
    substituto,
    opcoesSubstituto,
    removendo,
    gere,
    carregar,
    escolherMinisterio,
    escalar,
    confirmar,
    abrirSubstituicao,
    substituir,
    remover,
  }
}

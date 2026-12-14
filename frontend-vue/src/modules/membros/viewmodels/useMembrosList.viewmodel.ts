import { computed, reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { MembroItem, MembrosRepository } from '../repository/membros.repository'
import { type Filtro, montarConsulta, TAMANHO_PAGINA } from '../use-cases/membros'

export interface ListaContexto {
  repo: MembrosRepository
  session: Session
  tr: Tradutor
}

export function useMembrosListViewModel({ repo, session, tr }: ListaContexto) {
  const filtro = reactive<Filtro>({ q: '', situacao: 'todos', vinculo: '' })
  const itens = shallowRef<MembroItem[]>([])
  const total = ref(0)
  const pagina = ref(1)
  const carregando = ref(true)
  const erro = ref<Mensagem | null>(null)

  /** Admin e Secretaria veem contato e podem cadastrar. */
  const gerencia = computed(() => session.pode('MembroEditar'))
  const proprioId = computed(() => session.usuario?.id ?? '')

  // Só a resposta da consulta mais recente é aplicada.
  let ultima = 0

  async function carregar(numero = pagina.value) {
    const consulta = ++ultima
    pagina.value = numero
    carregando.value = true
    erro.value = null
    try {
      const resposta = await repo.listar(montarConsulta(filtro, numero))
      if (consulta !== ultima) return
      itens.value = resposta.items
      total.value = resposta.total
      announce(tr.t('membros.lista.resultados', { total: resposta.total }))
    } catch (e) {
      if (consulta !== ultima) return
      erro.value = mensagemDeErro(e, tr.te)
      itens.value = []
      total.value = 0
      announce(tr.t(erro.value.key, erro.value.params), 'assertive')
    }
    carregando.value = false
  }

  /** Mudança de filtro volta à primeira página. */
  const buscar = () => carregar(1)

  return {
    filtro,
    itens,
    total,
    pagina,
    tamanho: TAMANHO_PAGINA,
    carregando,
    erro,
    gerencia,
    proprioId,
    carregar,
    buscar,
  }
}

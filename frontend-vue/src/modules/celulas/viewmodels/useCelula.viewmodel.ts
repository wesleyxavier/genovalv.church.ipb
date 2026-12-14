import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import { buscarPorNome } from '@/shared/helpers/pessoas'
import type { Pessoa } from '@/shared/http/pessoas'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { CelulaDetalhe, CelulasRepository, Participante, Reuniao } from '../repository/celulas.repository'

export interface CelulaContexto {
  repo: Pick<CelulasRepository, 'obter' | 'reunioes' | 'adicionar' | 'remover' | 'pessoas'>
  session: Session
  tr: Tradutor
  celulaId: string
}

/** Detalhe da célula: participantes e histórico de reuniões. */
export function useCelulaViewModel({ repo, session, tr, celulaId }: CelulaContexto) {
  const celula = shallowRef<CelulaDetalhe | null>(null)
  const reunioes = shallowRef<Reuniao[]>([])
  const pessoas = shallowRef<Pessoa[]>([])
  const busca = ref('')
  const removendo = shallowRef<Participante | null>(null)
  const carregando = ref(true)
  const { erro, ocupado, executar } = useAcao(tr)

  const gerencia = computed(() => session.pode('CelulaGerenciar'))
  const registra = computed(() => session.pode('CelulaRegistrarReuniao'))
  const sugestoes = computed(() =>
    buscarPorNome(pessoas.value, new Set(celula.value?.membros.map((m) => m.membro_id)), busca.value),
  )

  async function carregar() {
    await executar(async () => {
      const [detalhe, historico] = await Promise.all([repo.obter(celulaId), repo.reunioes(celulaId)])
      celula.value = detalhe
      reunioes.value = historico
      if (gerencia.value) pessoas.value = await repo.pessoas()
    })
    carregando.value = false
  }

  function alterar(mutacao: () => Promise<unknown>, mensagem: string) {
    return executar(async () => {
      await mutacao()
      celula.value = await repo.obter(celulaId)
      announce(mensagem)
    })
  }

  async function adicionar(pessoa: Pessoa) {
    const adicionado = await alterar(
      () => repo.adicionar(celulaId, pessoa.id),
      tr.t('celulas.detalhe.adicionado', { nome: pessoa.nome_completo }),
    )
    if (adicionado) busca.value = ''
  }

  async function confirmarRemocao() {
    const alvo = removendo.value
    if (!alvo) return
    removendo.value = null
    await alterar(() => repo.remover(celulaId, alvo.membro_id), tr.t('celulas.detalhe.removido', { nome: alvo.nome }))
  }

  return {
    celula,
    reunioes,
    busca,
    sugestoes,
    removendo,
    carregando,
    ocupado,
    erro,
    gerencia,
    registra,
    carregar,
    adicionar,
    confirmarRemocao,
  }
}

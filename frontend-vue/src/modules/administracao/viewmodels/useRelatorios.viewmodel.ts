import { ref, shallowRef } from 'vue'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { AdministracaoRepository, Relatorio } from '../repository/administracao.repository'
import { ultimosMeses } from '../use-cases/administracao'

export interface RelatoriosContexto {
  repo: AdministracaoRepository
  tr: Tradutor
  /** Data civil da igreja, `YYYY-MM-DD`. */
  hoje: string
}

export function useRelatoriosViewModel({ repo, tr, hoje }: RelatoriosContexto) {
  const meses = ultimosMeses(hoje)
  const mes = ref(meses[0]!)
  const dados = shallowRef<Relatorio | null>(null)
  const carregando = ref(true)
  const { erro, executar } = useAcao(tr)

  async function carregar() {
    carregando.value = true
    dados.value = null
    await executar(async () => {
      dados.value = await repo.relatorio(mes.value)
    })
    carregando.value = false
  }

  return { meses, mes, dados, carregando, erro, carregar }
}

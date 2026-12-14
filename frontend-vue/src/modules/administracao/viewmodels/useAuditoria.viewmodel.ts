import { reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { AdministracaoRepository, Autor, Registro } from '../repository/administracao.repository'
import { TAMANHO_PAGINA } from '../use-cases/administracao'

export function useAuditoriaViewModel({ repo, tr }: { repo: AdministracaoRepository; tr: Tradutor }) {
  const filtro = reactive({ usuario: '', dias: '30' })
  const autores = shallowRef<Autor[]>([])
  const itens = shallowRef<Registro[]>([])
  const total = ref(0)
  const pagina = ref(1)
  const carregando = ref(true)
  const { erro, executar } = useAcao(tr)

  async function carregar(numero = 1) {
    pagina.value = numero
    carregando.value = true
    const ok = await executar(async () => {
      const resposta = await repo.historico({ usuario: filtro.usuario, dias: filtro.dias, page: numero })
      itens.value = resposta.items
      total.value = resposta.total
      announce(tr.t('administracao.auditoria.resultados', { total: resposta.total }))
    })
    if (!ok) {
      itens.value = []
      total.value = 0
    }
    carregando.value = false
  }

  /** Autores do filtro e primeira página. Sem a lista de autores, o histórico ainda aparece. */
  async function iniciar() {
    autores.value = await repo.autores().catch(() => [])
    await carregar()
  }

  return { filtro, autores, itens, total, pagina, tamanho: TAMANHO_PAGINA, carregando, erro, carregar, iniciar }
}

import { reactive, ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { EstadoEvento, EventosRepository } from '../repository/eventos.repository'
import { camposDaTela, dadosDe, formularioDe, formularioVazio, validar } from '../use-cases/formulario'

export interface EventoFormContexto {
  /** Ausente na criação. */
  id?: string
  repo: EventosRepository
  tr: Tradutor
  aoSalvar: (id: string) => unknown
}

export function useEventoFormViewModel({ id, repo, tr, aoSalvar }: EventoFormContexto) {
  const form = reactive(formularioVazio())
  const estado = ref<EstadoEvento>('RASCUNHO')
  const carregando = ref(Boolean(id))
  /** Sem o registro carregado, o formulário de edição não aparece. */
  const pronto = ref(!id)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  async function carregar() {
    if (!id) return
    pronto.value = await executar(async () => {
      const evento = await repo.obter(id)
      Object.assign(form, formularioDe(evento))
      estado.value = evento.estado
    })
    carregando.value = false
  }

  async function salvar(publicar: boolean) {
    if (invalido(validar(form))) return
    const sucesso = await executar(async () => {
      let salvo = id
      if (salvo) {
        await repo.atualizar(salvo, dadosDe(form))
        if (publicar) await repo.publicar(salvo)
      } else {
        salvo = (await repo.criar(dadosDe(form), publicar)).id
      }
      announce(tr.t(publicar ? 'eventos.publicado' : 'eventos.salvo'))
      await aoSalvar(salvo)
    })
    if (!sucesso) erros.value = camposDaTela(erros.value)
  }

  return { form, estado, carregando, pronto, salvando: ocupado, erro, erros, carregar, salvar }
}

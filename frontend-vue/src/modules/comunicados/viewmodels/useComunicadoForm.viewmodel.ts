import { reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { ComunicadosRepository, SituacaoComunicado } from '../repository/comunicados.repository'
import { dadosDe, formularioDe, formularioVazio, validar } from '../use-cases/comunicados'

export interface ComunicadoFormContexto {
  /** Ausente na criação. */
  id?: string
  repo: ComunicadosRepository
  tr: Tradutor
  hoje: () => string
  aoSalvar: (id: string) => unknown
}

export function useComunicadoFormViewModel({ id, repo, tr, hoje, aoSalvar }: ComunicadoFormContexto) {
  const form = reactive(formularioVazio())
  const arquivo = shallowRef<File | null>(null)
  const situacao = ref<SituacaoComunicado>('RASCUNHO')
  const carregando = ref(Boolean(id))
  /** Sem o registro carregado, o formulário de edição não aparece. */
  const pronto = ref(!id)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  async function carregar() {
    if (!id) return
    pronto.value = await executar(async () => {
      const comunicado = await repo.obter(id)
      Object.assign(form, formularioDe(comunicado))
      situacao.value = comunicado.situacao
    })
    carregando.value = false
  }

  function escolher(novo: File | null) {
    arquivo.value = novo
  }

  function removerImagem() {
    form.imagem_key = ''
    arquivo.value = null
  }

  async function enviarImagem(): Promise<string> {
    const escolhido = arquivo.value
    if (!escolhido) return form.imagem_key
    const { key, url } = await repo.urlImagem(escolhido.type, escolhido.size)
    await repo.enviarImagem(url, escolhido)
    // Uma nova tentativa não envia o mesmo arquivo de novo.
    form.imagem_key = key
    arquivo.value = null
    return key
  }

  async function salvar(publicar: boolean) {
    if (invalido(validar(form, arquivo.value, hoje()))) return
    await executar(async () => {
      const dados = dadosDe(form, await enviarImagem())
      let salvo = id
      if (salvo) {
        await repo.atualizar(salvo, dados)
        if (publicar) await repo.publicar(salvo)
      } else {
        salvo = (await repo.criar(dados, publicar)).id
      }
      announce(tr.t(publicar ? 'comunicados.publicado' : 'comunicados.salvo'))
      await aoSalvar(salvo)
    })
  }

  return { form, arquivo, situacao, carregando, pronto, salvando: ocupado, erro, erros, carregar, escolher, removerImagem, salvar }
}

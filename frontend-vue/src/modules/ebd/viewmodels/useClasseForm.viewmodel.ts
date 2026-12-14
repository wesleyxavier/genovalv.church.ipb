import { computed, reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { errosDeCampo, type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Tradutor } from '@/shared/types/tradutor'
import type { EbdRepository, Pessoa } from '../repository/ebd.repository'
import { formularioVazio, paraDados, separarProfessores, validarClasse } from '../use-cases/classes'

export interface ClasseFormContexto {
  repo: EbdRepository
  tr: Tradutor
  /** Ausente no cadastro. */
  classeId?: string
  aoSalvar: (id: string) => unknown
}

export function useClasseFormViewModel({ repo, tr, classeId, aoSalvar }: ClasseFormContexto) {
  const form = reactive(formularioVazio())
  const pessoas = shallowRef<Pessoa[]>([])
  const erros = ref<Record<string, string>>({})
  const erro = ref<Mensagem | null>(null)
  const carregando = ref(true)
  const salvando = ref(false)

  const opcoes = computed(() => separarProfessores(pessoas.value))

  function falha(e: unknown) {
    erro.value = mensagemDeErro(e, tr.te)
    announce(tr.t(erro.value.key, erro.value.params), 'assertive')
  }

  async function carregar() {
    try {
      const [lista, classe] = await Promise.all([repo.pessoas(), classeId ? repo.obterClasse(classeId) : null])
      pessoas.value = lista
      if (classe) {
        Object.assign(form, {
          nome: classe.nome,
          faixa_etaria: classe.faixa_etaria ?? '',
          professor_id: classe.professor_id,
          ativa: classe.ativa,
        })
      }
    } catch (e) {
      falha(e)
    }
    carregando.value = false
  }

  async function salvar() {
    if (salvando.value) return false
    erro.value = null
    erros.value = validarClasse(form)
    const primeiro = Object.values(erros.value)[0]
    if (primeiro) {
      announce(tr.t(primeiro), 'assertive')
      return false
    }
    salvando.value = true
    try {
      let id = classeId
      if (id) await repo.atualizarClasse(id, paraDados(form))
      else id = (await repo.criarClasse(paraDados(form))).id
      announce(tr.t(classeId ? 'ebd.form.atualizada' : 'ebd.form.criada'))
      await aoSalvar(id)
    } catch (e) {
      erros.value = errosDeCampo(e, tr.te)
      falha(e)
    }
    salvando.value = false
    return !erro.value
  }

  return { form, opcoes, erros, erro, carregando, salvando, carregar, salvar }
}

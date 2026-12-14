import { computed, reactive, ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { errosDeCampo, type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import { ApiError } from '@/shared/http/apiError'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { MembrosRepository } from '../repository/membros.repository'
import { dadosDe, fichaCompleta, formularioDe, formularioVazio } from '../use-cases/membros'

export interface FormContexto {
  repo: MembrosRepository
  session: Session
  tr: Tradutor
  /** Ausente no cadastro. */
  id?: string
  aoSalvar: (id: string) => unknown
}

/** Erros sem `fields` que apontam um campo do formulário. */
const CAMPO_DO_CODIGO: Record<string, string> = {
  ERR_CPF_DUPLICADO: 'cpf',
  ERR_CONSENTIMENTO_OBRIGATORIO: 'consentimento',
}

export function useMembroFormViewModel({ repo, session, tr, id, aoSalvar }: FormContexto) {
  const form = reactive(formularioVazio())
  const novo = !id
  const admin = computed(() => session.perfil === 'Admin')
  const carregando = ref(!novo)
  const salvando = ref(false)
  const erro = ref<Mensagem | null>(null)
  /** Campo para chave de i18n. */
  const campos = ref<Record<string, string>>({})

  function falhar(mensagem: Mensagem) {
    erro.value = mensagem
    announce(tr.t(mensagem.key, mensagem.params), 'assertive')
  }

  async function carregar() {
    if (!id) return
    try {
      const ficha = await repo.obter(id)
      if (fichaCompleta(ficha)) Object.assign(form, formularioDe(ficha))
    } catch (e) {
      falhar(mensagemDeErro(e, tr.te))
    }
    carregando.value = false
  }

  async function salvar() {
    if (salvando.value) return
    salvando.value = true
    erro.value = null
    campos.value = {}
    try {
      const dados = dadosDe(form, { novo, admin: admin.value })
      let salvo = id
      if (salvo) await repo.atualizar(salvo, dados)
      else salvo = (await repo.criar(dados)).id
      announce(tr.t(novo ? 'membros.form.criado' : 'membros.form.atualizado'))
      await aoSalvar(salvo)
    } catch (e) {
      campos.value = errosDeCampo(e, tr.te)
      const campo = e instanceof ApiError ? CAMPO_DO_CODIGO[e.code] : undefined
      if (campo) campos.value[campo] = `errors.${(e as ApiError).code}`
      falhar(mensagemDeErro(e, tr.te))
    }
    salvando.value = false
  }

  return { form, novo, admin, carregando, salvando, erro, campos, carregar, salvar }
}

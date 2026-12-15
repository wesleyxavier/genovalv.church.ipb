import { reactive, ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { PerfilRepository } from '../repository/perfil.repository'
import { dadosDe, type FormularioPerfil, formularioDe } from '../use-cases/perfil'

export interface EditarPerfilContexto {
  repo: PerfilRepository
  tr: Tradutor
  formatarTelefone: (telefone: string | null) => string
  aoSalvar: () => unknown
}

export function useEditarPerfilViewModel({ repo, tr, formatarTelefone, aoSalvar }: EditarPerfilContexto) {
  const form = reactive<FormularioPerfil>({ nome_completo: '', telefone: '', data_nascimento: '' })
  const email = ref('')
  const carregando = ref(true)
  /** Sem o cadastro carregado, o formulário não aparece para não gravar campos vazios. */
  const pronto = ref(false)
  const { erro, erros, ocupado, executar } = useAcao(tr)

  async function carregar() {
    pronto.value = await executar(async () => {
      const perfil = await repo.obter()
      Object.assign(form, formularioDe(perfil, formatarTelefone(perfil.telefone)))
      email.value = perfil.email ?? ''
    })
    carregando.value = false
  }

  async function salvar() {
    await executar(async () => {
      await repo.atualizar(dadosDe(form))
      announce(tr.t('perfil.editar.salvo'))
      await aoSalvar()
    })
  }

  return { form, email, carregando, pronto, salvando: ocupado, erro, erros, carregar, salvar }
}

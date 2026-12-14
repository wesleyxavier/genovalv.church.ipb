import { computed, reactive, ref } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { formatarDataHora } from '@/shared/helpers/format'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { AdministracaoRepository } from '../repository/administracao.repository'
import type { SaudeRepository } from '../repository/saude.repository'
import { validarIgreja } from '../use-cases/administracao'
import { type EstadoSistema, verificarSistema } from '../use-cases/verificar-sistema'

export interface ConfiguracoesContexto {
  repo: AdministracaoRepository
  saude: SaudeRepository
  session: Session
  tr: Tradutor
}

export function useConfiguracoesViewModel({ repo, saude, session, tr }: ConfiguracoesContexto) {
  const form = reactive({ nome: '', endereco: '' })
  const carregando = ref(true)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  const podeEditar = computed(() => session.pode('ConfiguracaoGerenciar'))
  const perfil = computed(() => session.perfil)
  const sessaoAte = computed(() => formatarDataHora(session.expiresAt))
  const aparelhoAte = computed(() => formatarDataHora(session.deviceExpiresAt))
  const sistema = ref<EstadoSistema>('verificando')

  async function verificar() {
    sistema.value = 'verificando'
    sistema.value = await verificarSistema(saude)
  }

  async function carregar() {
    await executar(async () => {
      const igreja = await repo.igreja()
      form.nome = igreja.nome
      form.endereco = igreja.endereco ?? ''
    })
    carregando.value = false
  }

  async function salvar() {
    if (invalido(validarIgreja(form))) return
    await executar(async () => {
      await repo.gravarIgreja({ nome: form.nome.trim(), endereco: form.endereco.trim() || null })
      announce(tr.t('administracao.configuracoes.salvo'))
    })
  }

  return {
    form,
    carregando,
    erro,
    erros,
    salvando: ocupado,
    podeEditar,
    perfil,
    sessaoAte,
    aparelhoAte,
    sistema,
    verificar,
    carregar,
    salvar,
  }
}

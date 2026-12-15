import { ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { ApiError } from '@/shared/http/apiError'
import { destinoSeguro } from '@/shared/helpers/dom'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Tradutor } from '@/shared/types/tradutor'
import type { UsuarioDev } from '../repository/auth.repository'
import type { SessaoDeps } from '../use-cases/carregar-sessao'
import { entrarComoUsuarioDev, listarUsuariosDev } from '../use-cases/entrar'

export interface AcessoContexto {
  deps: SessaoDeps
  tr: Tradutor
  navegar: (destino: string) => unknown
  destino: unknown
}

export function useAcessoViewModel({ deps, tr, navegar, destino }: AcessoContexto) {
  const usuarios = shallowRef<UsuarioDev[]>([])
  const carregando = ref(true)
  const erro = ref<Mensagem | null>(null)
  const entrando = ref<string | null>(null)
  /** Fora do `dev-auth` a rota não existe: a tela mostra somente o acesso por link. */
  const modoDev = ref(true)

  function falhar(mensagem: Mensagem) {
    erro.value = mensagem
    announce(tr.t(mensagem.key, mensagem.params), 'assertive')
  }

  async function carregar() {
    carregando.value = true
    erro.value = null
    try {
      usuarios.value = await listarUsuariosDev(deps)
    } catch (e) {
      if (e instanceof ApiError && e.status === 404) modoDev.value = false
      else falhar(mensagemDeErro(e, tr.te))
    } finally {
      carregando.value = false
    }
  }

  async function entrar(usuario: UsuarioDev) {
    if (entrando.value) return
    entrando.value = usuario.id
    erro.value = null
    try {
      if (await entrarComoUsuarioDev(deps, usuario.id)) {
        announce(tr.t('acesso.bemVindo', { nome: usuario.nome_exibicao }))
        await navegar(destinoSeguro(destino))
      } else {
        falhar({ key: 'acesso.falha', params: {} })
      }
    } finally {
      entrando.value = null
    }
  }

  return { usuarios, carregando, erro, entrando, modoDev, carregar, entrar }
}

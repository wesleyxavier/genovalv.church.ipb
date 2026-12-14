import type { UsuarioDev } from '../repository/auth.repository'
import { carregarSessao, type SessaoDeps } from './carregar-sessao'

export async function listarUsuariosDev(deps: Pick<SessaoDeps, 'repo'>): Promise<UsuarioDev[]> {
  const usuarios = await deps.repo.usuariosDev()
  return [...usuarios].sort((a, b) => a.nome_exibicao.localeCompare(b.nome_exibicao, 'pt-BR', { numeric: true }))
}

/** Acesso de desenvolvimento. `false` quando a sessão não pôde ser aberta. */
export async function entrarComoUsuarioDev(deps: SessaoDeps, id: string): Promise<boolean> {
  deps.devUser.set(id)
  if ((await carregarSessao(deps)) === 'ativa') return true
  deps.devUser.clear()
  deps.session.encerrar()
  return false
}

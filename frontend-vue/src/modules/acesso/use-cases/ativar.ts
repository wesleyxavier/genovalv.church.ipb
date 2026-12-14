import type { SairDeps } from './sair'
import { carregarSessao, type SessaoDeps } from './carregar-sessao'

export type AtivarDeps = SessaoDeps & Pick<SairDeps, 'outbox' | 'cache'>

export type ResultadoAtivacao = { entrou: true } | { entrou: false; pendentes: number }

/** O link leva o token no fragmento, que não chega ao servidor nem aos logs. */
export function tokenDoEndereco(hash: string): string {
  return new URLSearchParams(hash.slice(1)).get('token') ?? ''
}

/**
 * Confirma o convite e abre a sessão. Os dados locais da sessão anterior saem antes, e
 * itens ainda não enviados bloqueiam a troca de pessoa.
 */
export async function ativarConta(deps: AtivarDeps, token: string): Promise<ResultadoAtivacao> {
  const pendentes = await deps.outbox.count()
  if (pendentes) return { entrou: false, pendentes }
  const { usuario_id } = await deps.repo.aceitarConvite(token)
  await deps.cache.clear()
  deps.devUser.set(usuario_id)
  await carregarSessao(deps)
  return { entrou: true }
}

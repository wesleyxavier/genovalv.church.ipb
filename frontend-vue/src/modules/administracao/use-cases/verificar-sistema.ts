import type { SaudeRepository } from '../repository/saude.repository'

export type EstadoSistema = 'verificando' | 'ok' | 'falha'

export async function verificarSistema(repo: SaudeRepository): Promise<EstadoSistema> {
  try {
    return (await repo.health()).status === 'ok' ? 'ok' : 'falha'
  } catch {
    return 'falha'
  }
}

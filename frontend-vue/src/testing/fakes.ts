/** Fakes compartilhados dos testes. As fases seguintes reutilizam. */
import { vi } from 'vitest'
import type { SessaoDto } from '@/modules/acesso/repository/auth.repository'
import type { SairDeps } from '@/modules/acesso/use-cases/sair'
import { createSession } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'

export const sessaoDto: SessaoDto = {
  usuario: { id: 'u1', nome_exibicao: 'Exemplo 1' },
  perfil: 'Admin',
  permissoes: [{ acao: 'MembroListar', escopo: 'Global' }],
  indexeddb_key_b64: 'QUJD',
  expires_at: '2026-12-14T12:30:00Z',
  device_expires_at: '2026-12-21T12:00:00Z',
}

export const chave = {} as CryptoKey

export function fakeDevUser(inicial: string | null = 'u1') {
  let id = inicial
  return {
    get: () => id,
    set: (novo: string) => {
      id = novo
    },
    clear: () => {
      id = null
    },
  }
}

export function fakeDeps(devUserId: string | null = 'u1') {
  return {
    repo: {
      me: vi.fn(async () => structuredClone(sessaoDto)),
      usuariosDev: vi.fn(async () => [
        { id: 'u10', nome_exibicao: 'Exemplo 10', perfil: 'Membro' as const },
        { id: 'u2', nome_exibicao: 'Exemplo 2', perfil: 'Secretaria' as const },
      ]),
      logout: vi.fn(async () => undefined),
      solicitarLink: vi.fn<(email: string) => Promise<undefined>>(async () => undefined),
      aceitarConvite: vi.fn<(token: string) => Promise<{ usuario_id: string }>>(async () => ({ usuario_id: 'u2' })),
      encerrarSessoes: vi.fn(async () => undefined),
    },
    session: createSession(),
    devUser: fakeDevUser(devUserId),
    importKey: vi.fn(async () => chave),
    outbox: { count: vi.fn(async () => 0), flush: vi.fn(async () => undefined) },
    cache: { clear: vi.fn(async () => undefined) },
    sender: vi.fn(async () => undefined),
    online: vi.fn(() => true),
  } satisfies SairDeps & { importKey: unknown }
}

export const tr: Tradutor = {
  t: (key, params) => (params ? `${key} ${JSON.stringify(params)}` : key),
  te: (key) => key !== 'errors.ERR_DESCONHECIDO',
}

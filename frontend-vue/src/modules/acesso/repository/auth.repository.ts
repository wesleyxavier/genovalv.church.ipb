import { type ApiClient, api } from '@/shared/http/apiClient'
import type { DadosSessao, Perfil } from '@/shared/session/session'

export interface SessaoDto extends DadosSessao {
  indexeddb_key_b64: string
}

export interface UsuarioDev {
  id: string
  nome_exibicao: string
  perfil: Perfil
}

export interface AuthRepository {
  me(): Promise<SessaoDto>
  usuariosDev(): Promise<UsuarioDev[]>
  logout(): Promise<void>
  /** Resposta igual para e-mail cadastrado ou não. */
  solicitarLink(email: string): Promise<void>
  aceitarConvite(token: string): Promise<{ usuario_id: string }>
  encerrarSessoes(): Promise<void>
}

export function createAuthRepository(client: ApiClient = api): AuthRepository {
  return {
    me: () => client.get<SessaoDto>('/auth/me'),
    usuariosDev: async () => (await client.get<{ items: UsuarioDev[] }>('/auth/dev-usuarios')).items,
    logout: () => client.post<void>('/auth/logout'),
    solicitarLink: (email) => client.post<void>('/auth/link', { email }),
    aceitarConvite: (token) => client.post<{ usuario_id: string }>('/auth/convites/aceitar', { token }),
    encerrarSessoes: () => client.post<void>('/auth/sessoes/encerrar', {}),
  }
}

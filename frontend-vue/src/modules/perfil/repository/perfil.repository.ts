import type { ApiClient } from '@/shared/http/apiClient'
import type { Perfil } from '@/shared/session/session'

/** Somente Dados Pessoais e Família da própria pessoa. */
export interface MeuPerfil {
  id: string
  nome_completo: string
  nome_exibicao: string
  perfil: Perfil
  email: string | null
  telefone: string | null
  data_nascimento: string | null
  membro_desde: string
  familia: string | null
  familiares: string[]
}

/** Únicos campos que a própria pessoa altera. */
export interface DadosPerfil {
  nome_completo: string
  telefone: string | null
  data_nascimento: string | null
}

export interface PerfilRepository {
  obter(): Promise<MeuPerfil>
  atualizar(dados: DadosPerfil): Promise<void>
}

export function createPerfilRepository(api: ApiClient): PerfilRepository {
  return {
    obter: () => api.get('/perfil'),
    atualizar: (dados) => api.put('/perfil', dados, { idempotencyKey: true }),
  }
}

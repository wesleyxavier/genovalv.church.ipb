import type { ApiClient } from '@/shared/http/apiClient'

export interface ProximoEvento {
  id: string
  titulo: string
  /** `YYYY-MM-DDTHH:MM` em America/Sao_Paulo. */
  inicio: string
  local: string | null
  inscrito: boolean
}

export interface Aviso {
  id: string
  titulo: string
  data_publicacao: string | null
  novo: boolean
}

export interface PainelMembro {
  eventos: ProximoEvento[]
  /** Inscrições em eventos que ainda não terminaram. */
  inscricoes: number
  comunicados: Aviso[]
}

export type TipoTarefa = 'COMUNICADOS_RASCUNHO' | 'EVENTOS_RASCUNHO' | 'CONVITES_SEM_USO' | 'AVISO_DA_SEMANA'

export interface Tarefa {
  tipo: TipoTarefa
  total: number
}

export interface PainelAdministrativo {
  membros: number
  eventos: number
  avisos: number
  tarefas: Tarefa[]
}

export interface Aniversariante {
  id: string
  nome: string
  /** Data da comemoração no ano corrente. */
  data: string
  idade: number
}

export interface Aniversariantes {
  mes: number
  items: Aniversariante[]
}

export interface PainelRepository {
  membro(): Promise<PainelMembro>
  administrativo(): Promise<PainelAdministrativo>
  aniversariantes(mes?: number): Promise<Aniversariantes>
}

export function createPainelRepository(api: ApiClient): PainelRepository {
  return {
    membro: () => api.get('/painel/membro'),
    administrativo: () => api.get('/painel/administrativo'),
    aniversariantes: (mes) => api.get('/aniversariantes', { mes }),
  }
}

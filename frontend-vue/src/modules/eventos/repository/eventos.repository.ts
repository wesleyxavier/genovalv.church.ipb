import type { ApiClient, Page } from '@/shared/http/apiClient'

export type EstadoEvento = 'RASCUNHO' | 'PUBLICADO' | 'CANCELADO'

export interface Evento {
  id: string
  titulo: string
  descricao: string | null
  /** `YYYY-MM-DDTHH:MM` em America/Sao_Paulo. */
  inicio: string
  fim: string
  local: string | null
  responsavel: string | null
  estado: EstadoEvento
  encerrado: boolean
  inscrito: boolean
  /** Somente para quem gerencia. */
  total_inscritos?: number
}

export interface DadosEvento {
  titulo: string
  descricao: string | null
  inicio: string
  fim: string
  local: string | null
  responsavel: string | null
}

export interface EventosRepository {
  doMes(mes: string): Promise<Evento[]>
  obter(id: string): Promise<Evento>
  criar(dados: DadosEvento, publicar: boolean): Promise<{ id: string }>
  atualizar(id: string, dados: DadosEvento): Promise<unknown>
  publicar(id: string): Promise<unknown>
  cancelar(id: string): Promise<unknown>
  inscrever(id: string): Promise<unknown>
  desinscrever(id: string): Promise<unknown>
  inscricoes(page: number): Promise<Page<Evento>>
}

export function createEventosRepository(api: ApiClient): EventosRepository {
  const rota = (id: string) => `/eventos/${encodeURIComponent(id)}`
  const chave = { idempotencyKey: true }
  return {
    doMes: async (mes) => (await api.get<{ items: Evento[] }>('/eventos', { mes })).items,
    obter: (id) => api.get(rota(id)),
    criar: (dados, publicar) => api.post('/eventos', { ...dados, publicar }, chave),
    atualizar: (id, dados) => api.put(rota(id), dados, chave),
    publicar: (id) => api.post(`${rota(id)}/publicacao`, undefined, chave),
    cancelar: (id) => api.post(`${rota(id)}/cancelamento`, undefined, chave),
    inscrever: (id) => api.put(`${rota(id)}/inscricao`, undefined, chave),
    desinscrever: (id) => api.delete(`${rota(id)}/inscricao`, chave),
    inscricoes: (page) => api.get('/inscricoes', { page }),
  }
}

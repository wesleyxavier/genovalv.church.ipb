import type { ApiClient, Page } from '@/shared/http/apiClient'
import { listarPessoas, type Pessoa } from '@/shared/http/pessoas'

export interface Celula {
  id: string
  nome: string
  lider_id: string
  lider_nome: string
  anfitriao_nome: string
  dia_semana: number
  horario: string
  ativa: boolean
  total_membros: number
}

export interface Participante {
  membro_id: string
  nome: string
}

export interface CelulaDetalhe extends Celula {
  membros: Participante[]
}

export type DadosCelula = Pick<Celula, 'nome' | 'lider_id' | 'anfitriao_nome' | 'dia_semana' | 'horario' | 'ativa'>

export interface DadosReuniao {
  data_reuniao: string
  presentes_qtd: number
  visitantes_qtd: number
  oferta_centavos: number
  pedidos_oracao: string | null
}

export interface Reuniao extends DadosReuniao {
  id: string
}

export interface CelulasRepository {
  listar(): Promise<Celula[]>
  obter(id: string): Promise<CelulaDetalhe>
  criar(dados: DadosCelula): Promise<{ id: string }>
  atualizar(id: string, dados: DadosCelula): Promise<void>
  adicionar(id: string, membroId: string): Promise<void>
  remover(id: string, membroId: string): Promise<void>
  /** As 100 reuniões mais recentes. */
  reunioes(id: string): Promise<Reuniao[]>
  registrar(id: string, dados: DadosReuniao): Promise<{ id: string }>
  corrigir(id: string, reuniaoId: string, dados: DadosReuniao): Promise<void>
  /** Todos os membros ativos (Admin e Secretaria). */
  pessoas(): Promise<Pessoa[]>
}

export function createCelulasRepository(api: ApiClient): CelulasRepository {
  const id = encodeURIComponent
  const celula = (celulaId: string) => `/celulas/${id(celulaId)}`
  const participante = (celulaId: string, membroId: string) => `${celula(celulaId)}/membros/${id(membroId)}`
  const chave = { idempotencyKey: true }
  return {
    listar: async () => (await api.get<{ items: Celula[] }>('/celulas')).items,
    obter: (celulaId) => api.get(celula(celulaId)),
    criar: (dados) => api.post('/celulas', dados, chave),
    atualizar: (celulaId, dados) => api.put(celula(celulaId), dados, chave),
    adicionar: (celulaId, membroId) => api.put(participante(celulaId, membroId), undefined, chave),
    remover: (celulaId, membroId) => api.delete(participante(celulaId, membroId), chave),
    reunioes: async (celulaId) =>
      (await api.get<Page<Reuniao>>(`${celula(celulaId)}/reunioes`, { page_size: 100 })).items,
    registrar: (celulaId, dados) => api.post(`${celula(celulaId)}/reunioes`, dados, chave),
    corrigir: (celulaId, reuniaoId, dados) => api.put(`${celula(celulaId)}/reunioes/${id(reuniaoId)}`, dados, chave),
    pessoas: () => listarPessoas(api),
  }
}

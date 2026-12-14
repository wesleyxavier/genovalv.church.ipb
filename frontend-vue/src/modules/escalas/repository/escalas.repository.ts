import type { ApiClient, Page } from '@/shared/http/apiClient'
import { listarPessoas, type Pessoa } from '@/shared/http/pessoas'

export interface ItemEscala {
  id: string
  ministerio: string
  funcao: string
  membro_id: string
  nome: string
  confirmado: boolean
}

export interface Culto {
  id: string
  titulo: string
  data_culto: string
  horario_inicio: string
  horario_fim: string
  itens: ItemEscala[]
}

export type DadosCulto = Pick<Culto, 'titulo' | 'data_culto' | 'horario_inicio' | 'horario_fim'>

export interface DadosItem {
  ministerio: string
  funcao: string
  membro_id: string
}

export interface Candidato {
  membro_id: string
  nome: string
  equipe: boolean
  ocupado: string | null
}

export interface Vinculado {
  membro_id: string
  nome: string
}

export interface Ministerio {
  nome: string
  lideres: Vinculado[]
  membros: Vinculado[]
}

export type Papel = 'lideres' | 'membros'
export type Periodo = 'proximos' | 'anteriores'

export interface Pacote {
  gerado_em: string
  hoje: string
  cultos: Culto[]
}

export interface EscalasRepository {
  listar(periodo: Periodo): Promise<Culto[]>
  obter(cultoId: string): Promise<Culto>
  criarCulto(dados: DadosCulto): Promise<{ id: string }>
  atualizarCulto(id: string, dados: DadosCulto): Promise<void>
  excluirCulto(id: string): Promise<void>
  escalar(cultoId: string, dados: DadosItem): Promise<{ id: string }>
  alterarItem(id: string, dados: { funcao?: string; confirmado?: boolean }): Promise<void>
  substituir(id: string, membroId: string): Promise<void>
  remover(id: string): Promise<void>
  candidatos(cultoId: string, ministerio: string): Promise<Candidato[]>
  ministerios(): Promise<Ministerio[]>
  vincular(ministerio: string, papel: Papel, membroId: string): Promise<void>
  desvincular(ministerio: string, papel: Papel, membroId: string): Promise<void>
  pacote(): Promise<Pacote>
  /** Todos os membros ativos (Admin e Secretaria). */
  pessoas(): Promise<Pessoa[]>
}

export function createEscalasRepository(api: ApiClient): EscalasRepository {
  const id = encodeURIComponent
  const culto = (cultoId: string) => `/cultos/${id(cultoId)}`
  const item = (itemId: string) => `/escalas/${id(itemId)}`
  const vinculo = (ministerio: string, papel: Papel, membroId: string) =>
    `/ministerios/${id(ministerio)}/${papel}/${id(membroId)}`
  const chave = { idempotencyKey: true }
  return {
    listar: async (periodo) => (await api.get<Page<Culto>>('/cultos', { periodo, page_size: 30 })).items,
    obter: (cultoId) => api.get(`${culto(cultoId)}/escalas`),
    criarCulto: (dados) => api.post('/cultos', dados, chave),
    atualizarCulto: (cultoId, dados) => api.put(culto(cultoId), dados, chave),
    excluirCulto: (cultoId) => api.delete(culto(cultoId), chave),
    escalar: (cultoId, dados) => api.post(`${culto(cultoId)}/escalas`, dados, chave),
    alterarItem: (itemId, dados) => api.put(item(itemId), dados, chave),
    substituir: (itemId, membroId) => api.post(`${item(itemId)}/substituicao`, { membro_id: membroId }, chave),
    remover: (itemId) => api.delete(item(itemId), chave),
    candidatos: async (cultoId, ministerio) =>
      (await api.get<{ items: Candidato[] }>(`${culto(cultoId)}/candidatos`, { ministerio })).items,
    ministerios: async () => (await api.get<{ items: Ministerio[] }>('/ministerios')).items,
    vincular: (ministerio, papel, membroId) => api.put(vinculo(ministerio, papel, membroId), undefined, chave),
    desvincular: (ministerio, papel, membroId) => api.delete(vinculo(ministerio, papel, membroId), chave),
    pacote: () => api.get('/escalas/offline-pacote'),
    pessoas: () => listarPessoas(api),
  }
}

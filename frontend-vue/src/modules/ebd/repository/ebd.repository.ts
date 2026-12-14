import type { ApiClient, Page } from '@/shared/http/apiClient'
import { listarPessoas, type Pessoa } from '@/shared/http/pessoas'

export type { Pessoa }

export interface Classe {
  id: string
  nome: string
  faixa_etaria: string | null
  professor_id: string
  professor_nome: string
  ativa: boolean
  total_alunos: number
}

export interface Aluno {
  membro_id: string
  nome: string
}

export type ClasseDetalhe = Classe & { alunos: Aluno[] }

export interface DadosClasse {
  nome: string
  faixa_etaria: string | null
  professor_id: string
  ativa: boolean
}

export interface Marcado {
  valor: number
  updated_at: string | null
}

export interface PresencaGravada {
  membro_id: string
  presente: boolean
  updated_at: string
}

export interface Chamada {
  classe_id: string
  data_aula: string
  registrada: boolean
  visitantes_qtd: Marcado
  biblias_qtd: Marcado
  revistas_qtd: Marcado
  oferta_centavos: Marcado
  oferta_status: 'PENDENTE' | 'CONFIRMADA' | null
  presencas: PresencaGravada[]
}

export type Folha = Chamada & { classe: Classe; alunos: Aluno[] }

export interface ResultadoGravacao {
  chamada: Chamada
  warnings: string[]
}

export interface Pacote {
  gerado_em: string
  hoje: string
  classes: ClasseDetalhe[]
  chamadas: Chamada[]
}

export interface ResumoChamada {
  data_aula: string
  presentes: number
  total: number
  visitantes_qtd: number
  biblias_qtd: number
  revistas_qtd: number
  oferta_centavos: number
}

export interface EbdRepository {
  listarClasses(): Promise<Classe[]>
  obterClasse(id: string): Promise<ClasseDetalhe>
  criarClasse(dados: DadosClasse): Promise<{ id: string }>
  atualizarClasse(id: string, dados: DadosClasse): Promise<void>
  matricular(classeId: string, membroId: string): Promise<void>
  desmatricular(classeId: string, membroId: string): Promise<void>
  historico(classeId: string): Promise<ResumoChamada[]>
  obterChamada(classeId: string, data: string): Promise<Folha>
  pacote(): Promise<Pacote>
  /** Todos os membros ativos (Admin e Secretaria). */
  pessoas(): Promise<Pessoa[]>
}

export function createEbdRepository(api: ApiClient): EbdRepository {
  const classe = (id: string) => `/ebd/classes/${encodeURIComponent(id)}`
  const matricula = (id: string, membroId: string) => `${classe(id)}/matriculas/${encodeURIComponent(membroId)}`
  return {
    listarClasses: async () => (await api.get<{ items: Classe[] }>('/ebd/classes')).items,
    obterClasse: (id) => api.get(classe(id)),
    criarClasse: (dados) => api.post('/ebd/classes', dados, { idempotencyKey: true }),
    atualizarClasse: (id, dados) => api.put(classe(id), dados, { idempotencyKey: true }),
    matricular: (id, membroId) => api.put(matricula(id, membroId), undefined, { idempotencyKey: true }),
    desmatricular: (id, membroId) => api.delete(matricula(id, membroId), { idempotencyKey: true }),
    historico: async (id) =>
      (await api.get<Page<ResumoChamada>>(`${classe(id)}/chamadas`, { page_size: 8 })).items,
    obterChamada: (id, data) => api.get(`${classe(id)}/chamadas/${encodeURIComponent(data)}`),
    pacote: () => api.get('/ebd/offline-pacote'),
    pessoas: () => listarPessoas(api),
  }
}

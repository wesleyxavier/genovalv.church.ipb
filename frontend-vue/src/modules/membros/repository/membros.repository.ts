import type { ApiClient, Page } from '@/shared/http/apiClient'
import type { Perfil } from '@/shared/session/session'

export type Vinculo = 'MEMBRO' | 'CONGREGADO' | 'VISITANTE'

export interface MembroBasico {
  id: string
  nome_completo: string
  nome_exibicao: string
  perfil: Perfil
  vinculo: Vinculo
  ativo: boolean
}

/** E-mail e CPF mascarado só chegam para Admin e Secretaria. */
export interface MembroItem extends MembroBasico {
  email?: string
  cpf_mascarado?: string
  familia?: string
}

export interface Cadastro extends MembroBasico {
  cpf: string | null
  telefone: string | null
  email: string | null
  data_batismo: string | null
  consentimento_lgpd_versao: string
  consentimento_lgpd_em: string
  retencao_ate: string | null
  anonimizado_em: string | null
  created_at: string
  data_nascimento: string | null
  familia_id: string | null
  familia: string | null
}

export interface Vinculos {
  turmas: string[]
  celulas: string[]
  ministerios: string[]
  familiares: string[]
}

export type FichaCompleta = Cadastro & { vinculos: Vinculos }

/** Perfis de escopo restrito recebem somente os dados básicos. */
export type Ficha = MembroBasico | FichaCompleta

export interface Presenca {
  data_aula: string
  classe: string
  presente: boolean
}

export interface Contribuicao {
  data: string
  competencia: string
  fundo: string
  categoria: string
  tipo: 'ENTRADA' | 'SAIDA' | 'ESTORNO'
  valor_centavos: number
  estornado: boolean
}

export interface Exportacao {
  gerado_em: string
  cadastro: Cadastro
  vinculos: Vinculos
  presencas: Presenca[]
  contribuicoes: Contribuicao[]
}

export interface DadosMembro {
  nome_completo: string
  nome_exibicao: string
  cpf: string | null
  telefone: string | null
  email: string | null
  data_batismo: string | null
  data_nascimento: string | null
  vinculo: Vinculo
  perfil?: Perfil
  consentimento_lgpd_versao?: string | null
}

export interface Familia {
  id: string
  nome: string
  total: number
}

/** Família existente, nova ou nenhuma (`familia_id: null`). */
export type DestinoFamilia = { familia_id: string | null } | { nova: string }

/** `link_simulado` só existe no ambiente de desenvolvimento. */
export interface Convite {
  id: string
  link_simulado?: string
}

export type Consulta = Record<string, string | number | undefined>

export type AcaoSituacao = 'inativacao' | 'reativacao' | 'anonimizacao'

export interface MembrosRepository {
  listar(consulta: Consulta): Promise<Page<MembroItem>>
  obter(id: string): Promise<Ficha>
  criar(dados: DadosMembro): Promise<{ id: string }>
  atualizar(id: string, dados: DadosMembro): Promise<void>
  alterarSituacao(id: string, acao: AcaoSituacao): Promise<void>
  exportar(id: string): Promise<Exportacao>
  familias(): Promise<Familia[]>
  definirFamilia(id: string, destino: DestinoFamilia): Promise<void>
  convidar(id: string): Promise<Convite>
}

export function createMembrosRepository(api: ApiClient): MembrosRepository {
  const caminho = (id: string) => `/membros/${encodeURIComponent(id)}`
  return {
    listar: (consulta) => api.get('/membros', consulta),
    obter: (id) => api.get(caminho(id)),
    criar: (dados) => api.post('/membros', dados, { idempotencyKey: true }),
    atualizar: (id, dados) => api.put(caminho(id), dados, { idempotencyKey: true }),
    alterarSituacao: (id, acao) => api.post(`${caminho(id)}/${acao}`, undefined, { idempotencyKey: true }),
    exportar: (id) => api.get(`${caminho(id)}/exportacao-lgpd`),
    familias: async () => (await api.get<{ items: Familia[] }>('/familias')).items,
    definirFamilia: (id, destino) => api.put(`${caminho(id)}/familia`, destino, { idempotencyKey: true }),
    // Sem chave de idempotência: a resposta de desenvolvimento leva o token.
    convidar: (id) => api.post('/auth/convites', { membro_id: id }),
  }
}

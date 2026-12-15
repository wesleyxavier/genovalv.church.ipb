import type { ApiClient, Page } from '@/shared/http/apiClient'
import type { Perfil } from '@/shared/session/session'

export interface Usuario {
  id: string
  nome: string
  email: string | null
  perfil: Perfil
  bloqueado: boolean
  sessoes: number
  convite_pendente: boolean
}

/** Somente identificadores e códigos: o histórico não guarda dado pessoal. */
export interface Registro {
  id: string
  usuario: string
  acao: string
  entidade: string
  em: string
}

export interface Autor {
  id: string
  nome: string
}

export interface Relatorio {
  mes: string
  membros: { total: number; vinculos: { vinculo: string; total: number }[] }
  eventos: { id: string; titulo: string; inicio: string; estado: string; inscritos: number }[]
  /** `null` para quem não acessa o financeiro. */
  contribuicoes: { total_centavos: number; fundos: { fundo: string; total_centavos: number }[] } | null
}

export interface Igreja {
  nome: string
  endereco: string | null
}

export type Consulta = Record<string, string | number | undefined>

export interface AdministracaoRepository {
  usuarios(consulta: Consulta): Promise<Page<Usuario>>
  mudarPerfil(id: string, perfil: Perfil): Promise<unknown>
  bloquear(id: string): Promise<unknown>
  desbloquear(id: string): Promise<unknown>
  revogar(id: string): Promise<unknown>
  /** `link_simulado` só existe no ambiente de desenvolvimento. */
  convidar(id: string): Promise<{ link_simulado?: string }>
  historico(consulta: Consulta): Promise<Page<Registro>>
  autores(): Promise<Autor[]>
  relatorio(mes: string): Promise<Relatorio>
  igreja(): Promise<Igreja>
  gravarIgreja(dados: Igreja): Promise<unknown>
}

export function createAdministracaoRepository(api: ApiClient): AdministracaoRepository {
  const rota = (id: string, acao: string) => `/usuarios/${encodeURIComponent(id)}/${acao}`
  const chave = { idempotencyKey: true }
  return {
    usuarios: (consulta) => api.get('/usuarios', consulta),
    mudarPerfil: (id, perfil) => api.put(rota(id, 'perfil'), { perfil }, chave),
    bloquear: (id) => api.post(rota(id, 'bloqueio'), {}, chave),
    desbloquear: (id) => api.post(rota(id, 'desbloqueio'), {}, chave),
    revogar: (id) => api.post(rota(id, 'revogacao'), {}, chave),
    convidar: (id) => api.post('/auth/convites', { membro_id: id }),
    historico: (consulta) => api.get('/auditoria', consulta),
    autores: async () => (await api.get<{ items: Autor[] }>('/auditoria/usuarios')).items,
    relatorio: (mes) => api.get('/relatorios', { mes }),
    igreja: () => api.get('/configuracoes'),
    gravarIgreja: (dados) => api.put('/configuracoes', dados, chave),
  }
}

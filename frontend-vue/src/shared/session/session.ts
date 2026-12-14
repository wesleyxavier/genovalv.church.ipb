import { markRaw, reactive } from 'vue'

export type Perfil =
  | 'Admin'
  | 'Secretaria'
  | 'Tesouraria'
  | 'ProfessorEBD'
  | 'LiderCelula'
  | 'LiderMinisterio'
  | 'Membro'

export type Escopo =
  | 'Global'
  | 'SuaTurma'
  | 'SuaCelula'
  | 'SuaEquipe'
  | 'SeuMinisterio'
  | 'Proprio'

/** Nome da variante de `Acao` no backend. */
export type Acao = string

export interface Permissao {
  acao: Acao
  escopo: Escopo
}

export interface Usuario {
  id: string
  nome_exibicao: string
}

export interface DadosSessao {
  usuario: Usuario
  perfil: Perfil
  permissoes: Permissao[]
  expires_at: string
  device_expires_at: string
}

export type StatusSessao = 'desconhecida' | 'anonima' | 'ativa' | 'offline' | 'indisponivel'

export function createSession() {
  return reactive({
    status: 'desconhecida' as StatusSessao,
    usuario: null as Usuario | null,
    perfil: null as Perfil | null,
    permissoes: [] as Permissao[],
    expiresAt: '',
    deviceExpiresAt: '',
    /** Chave AES não exportável, somente em memória. */
    key: null as CryptoKey | null,

    ativar(dados: DadosSessao, key: CryptoKey) {
      this.status = 'ativa'
      this.usuario = dados.usuario
      this.perfil = dados.perfil
      this.permissoes = dados.permissoes
      this.expiresAt = dados.expires_at
      this.deviceExpiresAt = dados.device_expires_at
      this.key = markRaw(key)
    },

    encerrar(status: StatusSessao = 'anonima') {
      this.status = status
      this.usuario = null
      this.perfil = null
      this.permissoes = []
      this.expiresAt = ''
      this.deviceExpiresAt = ''
      this.key = null
    },

    pode(acao?: Acao): boolean {
      return !acao || this.permissoes.some((p) => p.acao === acao)
    },

    escopo(acao: Acao): Escopo | null {
      return this.permissoes.find((p) => p.acao === acao)?.escopo ?? null
    },
  })
}

export type Session = ReturnType<typeof createSession>

export const session = createSession()

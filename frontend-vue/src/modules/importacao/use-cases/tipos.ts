export type Tipo = 'MEMBROS' | 'SALDOS'

/** Registro enviado ao servidor: a linha da planilha e os campos já normalizados. */
export type Registro = { linha: number } & Record<string, string | number>

export interface Problema {
  campo: string
  codigo: string
}

export interface Rejeitada {
  linha: number
  rotulo: string
  problemas: Problema[]
}

export interface Conferencia {
  tipo: Tipo
  /** SHA-256 do tipo e do arquivo: identifica uma importação interrompida. */
  hash: string
  total: number
  registros: Registro[]
  rejeitadas: Rejeitada[]
}

/** Dados que o worker precisa para conferir sem acesso à sessão. */
export interface Contexto {
  /** `YYYY-MM-DD` no fuso da igreja. */
  hoje: string
  /** Códigos dos fundos ativos (somente saldos). */
  fundos: string[]
}

export interface Pedido {
  arquivo: File
  tipo: Tipo
  contexto: Contexto
}

export type Analise =
  | { ok: true; conferencia: Conferencia }
  | { ok: false; codigo: string; params: Record<string, string | number> }

import type { ApiClient } from '@/shared/http/apiClient'
import type { Registro, Tipo } from '../use-cases/tipos'

export interface Lote {
  import_id: string
  lote_seq: number
  tipo: Tipo
  registros: Registro[]
}

export interface ResultadoLote {
  lote_seq: number
  inseridos: number
  ignorados: number
}

export interface ImportacaoRepository {
  enviarLote(lote: Lote): Promise<ResultadoLote>
  /** Códigos dos fundos ativos. */
  fundos(): Promise<string[]>
}

export function createImportacaoRepository(api: ApiClient): ImportacaoRepository {
  return {
    // A repetição segura vem de `(import_id, lote_seq)`: cada tentativa usa uma chave nova.
    enviarLote: (lote) => api.post('/importacao/lote', lote, { idempotencyKey: true }),
    fundos: async () => {
      const { items } = await api.get<{ items: { codigo: string }[] }>('/financeiro/fundos')
      return items.map((f) => f.codigo)
    },
  }
}

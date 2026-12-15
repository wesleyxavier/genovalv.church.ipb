/** Envio em lotes atômicos e retomada sem duplicar (design D28). */
import type { ImportacaoRepository, ResultadoLote } from '../repository/importacao.repository'
import type { Conferencia, Registro } from './tipos'

export const TAMANHO_LOTE = 50

export interface LoteEnviado extends ResultadoLote {
  primeiraLinha: number
  ultimaLinha: number
}

export function dividir(registros: Registro[]): Registro[][] {
  return Array.from({ length: Math.ceil(registros.length / TAMANHO_LOTE) }, (_, i) =>
    registros.slice(i * TAMANHO_LOTE, (i + 1) * TAMANHO_LOTE),
  )
}

/** `import_id` de importações incompletas, por impressão digital do arquivo. Sem dado pessoal. */
export function criarRetomada(armazenamento: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>) {
  const chave = (hash: string) => `genova.importacao.${hash}`
  return {
    ler: (hash: string) => armazenamento.getItem(chave(hash)),
    gravar: (hash: string, importId: string) => armazenamento.setItem(chave(hash), importId),
    limpar: (hash: string) => armazenamento.removeItem(chave(hash)),
  }
}

export type Retomada = ReturnType<typeof criarRetomada>

export interface Envio {
  repo: Pick<ImportacaoRepository, 'enviarLote'>
  retomada: Retomada
  gerarId: () => string
  /** Lotes já aceitos nesta tela; o envio continua depois deles. */
  enviados: LoteEnviado[]
  aoEnviar: (lote: LoteEnviado) => void
}

/** Interrompe no primeiro lote recusado; os anteriores permanecem gravados. */
export async function enviarLotes(conferencia: Conferencia, envio: Envio): Promise<void> {
  const { repo, retomada, enviados } = envio
  const { hash, tipo } = conferencia
  const importId = retomada.ler(hash) ?? envio.gerarId()
  retomada.gravar(hash, importId)
  const lotes = dividir(conferencia.registros)
  for (let i = enviados.length; i < lotes.length; i++) {
    const registros = lotes[i]!
    const resultado = await repo.enviarLote({ import_id: importId, lote_seq: i + 1, tipo, registros })
    envio.aoEnviar({
      ...resultado,
      primeiraLinha: registros[0]!.linha,
      ultimaLinha: registros[registros.length - 1]!.linha,
    })
  }
  retomada.limpar(hash)
}

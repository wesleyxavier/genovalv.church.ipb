/** Leitura de CSV e XLSX. Roda somente no Web Worker (PRD §6.3, design D30). */
import Papa from 'papaparse'
import { conferir } from './conferir'
import type { Analise, Pedido, Tipo } from './tipos'

export const MAX_BYTES = 5 * 1024 * 1024
export const MAX_LINHAS = 5000

export const COLUNAS: Record<Tipo, { obrigatorias: string[]; opcionais: string[] }> = {
  MEMBROS: {
    obrigatorias: ['nome_completo', 'consentimento_em'],
    opcionais: ['nome_exibicao', 'cpf', 'telefone', 'email', 'data_batismo', 'vinculo'],
  },
  SALDOS: { obrigatorias: ['fundo', 'competencia', 'valor'], opcionais: ['descricao'] },
}

export class ArquivoInvalido extends Error {
  constructor(
    readonly codigo: string,
    readonly params: Record<string, string | number> = {},
  ) {
    super(codigo)
    this.name = 'ArquivoInvalido'
  }
}

export type LerPlanilha = (dados: ArrayBuffer) => Promise<unknown[][]>

export interface Tabela {
  /** Número da linha na planilha (o cabeçalho é a linha 1) e as células por coluna. */
  linhas: { linha: number; celulas: Record<string, unknown> }[]
}

/** UTF-8 ou, como o Excel em português costuma salvar, Windows-1252. */
function decodificar(dados: ArrayBuffer): string {
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(dados)
  } catch {
    return new TextDecoder('windows-1252').decode(dados)
  }
}

/** O separador é o mais frequente no cabeçalho, sem adivinhar pelas linhas de dados. */
function separador(texto: string): string {
  const cabecalho = texto.split('\n', 1)[0]!
  const vezes = (s: string) => cabecalho.split(s).length
  return [';', ',', '\t'].reduce((melhor, s) => (vezes(s) > vezes(melhor) ? s : melhor))
}

function lerCsv(dados: ArrayBuffer): unknown[][] {
  const texto = decodificar(dados)
  const resultado = Papa.parse<string[]>(texto, { delimiter: separador(texto) })
  if (resultado.errors.some((e) => e.type === 'Quotes')) throw new ArquivoInvalido('ERR_ARQUIVO_ILEGIVEL')
  return resultado.data
}

const vazia = (celula: unknown) => celula === null || celula === undefined || String(celula).trim() === ''

function nomeDaColuna(celula: unknown): string {
  return String(celula ?? '')
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .trim()
    .toLowerCase()
    .replace(/\s+/g, '_')
}

export function montarTabela(matriz: unknown[][], tipo: Tipo): Tabela {
  const [cabecalho, ...corpo] = matriz
  if (!cabecalho || cabecalho.every(vazia)) throw new ArquivoInvalido('ERR_ARQUIVO_VAZIO')

  const { obrigatorias, opcionais } = COLUNAS[tipo]
  const nomes = cabecalho.map(nomeDaColuna)
  const faltantes = obrigatorias.filter((c) => !nomes.includes(c))
  if (faltantes.length) throw new ArquivoInvalido('ERR_ARQUIVO_CABECALHO', { colunas: faltantes.join(', ') })

  // Colunas desconhecidas, como `perfil`, são descartadas aqui.
  const aceitas = [...obrigatorias, ...opcionais]
  const linhas = corpo
    .map((celulas, i) => ({ linha: i + 2, celulas }))
    .filter(({ celulas }) => !celulas.every(vazia))
    .map(({ linha, celulas }) => ({
      linha,
      celulas: Object.fromEntries(aceitas.map((c) => [c, celulas[nomes.indexOf(c)]])),
    }))
  if (!linhas.length) throw new ArquivoInvalido('ERR_ARQUIVO_VAZIO')
  if (linhas.length > MAX_LINHAS) throw new ArquivoInvalido('ERR_ARQUIVO_LINHAS', { maximo: MAX_LINHAS })
  return { linhas }
}

async function impressaoDigital(tipo: Tipo, dados: ArrayBuffer): Promise<string> {
  const digest = await crypto.subtle.digest('SHA-256', new Uint8Array(dados))
  return `${tipo}-${Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, '0')).join('')}`
}

async function ler(arquivo: File, lerPlanilha: LerPlanilha): Promise<{ matriz: unknown[][]; dados: ArrayBuffer }> {
  const extensao = /\.(csv|xlsx)$/i.exec(arquivo.name)?.[1]?.toLowerCase()
  if (!extensao) throw new ArquivoInvalido('ERR_ARQUIVO_FORMATO')
  if (arquivo.size > MAX_BYTES) throw new ArquivoInvalido('ERR_ARQUIVO_TAMANHO')
  if (!arquivo.size) throw new ArquivoInvalido('ERR_ARQUIVO_VAZIO')
  const dados = await arquivo.arrayBuffer()
  if (extensao === 'csv') return { dados, matriz: lerCsv(dados) }
  // A cópia preserva os bytes originais para a impressão digital.
  return { dados, matriz: await lerPlanilha(dados.slice(0)) }
}

/** Do arquivo escolhido ao relatório prévio; nada é enviado ao servidor. */
export async function analisar(pedido: Pedido, lerPlanilha: LerPlanilha): Promise<Analise> {
  try {
    const { matriz, dados } = await ler(pedido.arquivo, lerPlanilha)
    const tabela = montarTabela(matriz, pedido.tipo)
    const hash = await impressaoDigital(pedido.tipo, dados)
    return { ok: true, conferencia: { hash, ...conferir(pedido.tipo, tabela, pedido.contexto) } }
  } catch (e) {
    if (e instanceof ArquivoInvalido) return { ok: false, codigo: e.codigo, params: e.params }
    return { ok: false, codigo: 'ERR_ARQUIVO_ILEGIVEL', params: {} }
  }
}

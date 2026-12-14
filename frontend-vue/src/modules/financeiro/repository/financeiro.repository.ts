import type { ApiClient, Page } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { listarPessoas, type Pessoa } from '@/shared/http/pessoas'

export interface Fundo {
  id: string
  codigo: string
  nome: string
}

export type TipoLancamento = 'ENTRADA' | 'SAIDA' | 'ESTORNO'

export interface Lancamento {
  id: string
  competencia: string
  tipo: TipoLancamento
  categoria: string
  descricao: string
  valor_centavos: number
  fundo_id: string
  fundo_nome: string
  membro_nome: string | null
  autor_nome: string
  created_at: string
  estorno_de: string | null
  tipo_original: 'ENTRADA' | 'SAIDA' | null
  estornado: boolean
  tem_comprovante: boolean
}

export interface NovoLancamento {
  tipo: 'ENTRADA' | 'SAIDA'
  fundo_id: string
  categoria: string
  descricao: string
  valor_centavos: number
  competencia: string
  membro_id?: string
  comprovante_key?: string
  comprovante_sha256?: string
}

export interface FiltroLancamentos {
  competencia: string
  fundo_id: string
  tipo: string
  page: number
}

export interface DadosCompromisso {
  missionario_nome: string
  campo_missionario: string
  valor_mensal_centavos: number
  ativo: boolean
}

export interface Compromisso extends DadosCompromisso {
  id: string
}

export interface OfertaPendente {
  id: string
  classe: string
  data_aula: string
  valor_centavos: number
}

export interface Fechamento {
  competencia: string
  total_entradas_centavos: number
  total_saidas_centavos: number
  repasse_missoes_total_centavos: number
  complemento_caixa_missoes_centavos: number
  fechado_por_nome: string
  fechado_em: string
}

export interface SaldoFundo {
  fundo_id: string
  codigo: string
  nome: string
  saldo_anterior_centavos: number
  entradas_centavos: number
  saidas_centavos: number
  estornos_centavos: number
  saldo_final_centavos: number
}

export interface Balancete {
  competencia: string
  entradas_centavos: number
  saidas_centavos: number
  saldo_anterior_centavos: number
  saldo_final_centavos: number
  fundos: SaldoFundo[]
  categorias: { tipo: 'ENTRADA' | 'SAIDA'; categoria: string; valor_centavos: number }[]
  missoes: {
    total_compromissos_centavos: number
    arrecadado_centavos: number
    complemento_caixa_geral_centavos: number
    saldo_fundo_missoes_centavos: number
  }
  fechamento: Fechamento | null
}

export interface UrlAssinada {
  url: string
  expira_em: string
}

export interface FinanceiroRepository {
  fundos(): Promise<Fundo[]>
  balancete(competencia: string): Promise<Balancete>
  fechamentos(): Promise<Fechamento[]>
  fechar(competencia: string): Promise<unknown>
  lancamentos(filtro: FiltroLancamentos): Promise<Page<Lancamento>>
  lancar(dados: NovoLancamento, chave: string): Promise<{ id: string }>
  estornar(id: string, justificativa: string, chave: string): Promise<{ id: string }>
  urlComprovante(id: string): Promise<UrlAssinada>
  urlUpload(contentType: string, tamanho: number): Promise<UrlAssinada & { key: string }>
  /** Envia os bytes direto ao storage pela URL assinada. */
  enviarArquivo(url: string, arquivo: Blob): Promise<void>
  compromissos(): Promise<Compromisso[]>
  salvarCompromisso(dados: DadosCompromisso, id?: string): Promise<unknown>
  ofertas(): Promise<OfertaPendente[]>
  confirmarOferta(id: string, valorCentavos: number): Promise<{ id: string }>
  /** Membros ativos, para identificar o contribuinte. */
  contribuintes(): Promise<Pessoa[]>
}

export function createFinanceiroRepository(
  api: ApiClient,
  enviar: typeof fetch = (entrada, opcoes) => fetch(entrada, opcoes),
): FinanceiroRepository {
  const id = encodeURIComponent
  const base = '/financeiro'
  const chave = { idempotencyKey: true }
  const itens = async <T>(caminho: string) => (await api.get<{ items: T[] }>(`${base}${caminho}`)).items
  return {
    fundos: () => itens('/fundos'),
    balancete: (competencia) => api.get(`${base}/balancete`, { competencia }),
    fechamentos: () => itens('/fechamentos'),
    fechar: (competencia) => api.post(`${base}/fechamentos`, { competencia }, chave),
    lancamentos: (filtro) => api.get(`${base}/lancamentos`, { ...filtro }),
    lancar: (dados, idempotencyKey) => api.post(`${base}/lancamentos`, dados, { idempotencyKey }),
    estornar: (lancamentoId, justificativa, idempotencyKey) =>
      api.post(`${base}/lancamentos/${id(lancamentoId)}/estorno`, { justificativa }, { idempotencyKey }),
    urlComprovante: (lancamentoId) => api.get(`${base}/lancamentos/${id(lancamentoId)}/comprovante`),
    urlUpload: (content_type, tamanho_bytes) =>
      api.post(`${base}/comprovantes/url-upload`, { content_type, tamanho_bytes }),
    async enviarArquivo(url, arquivo) {
      let resposta: Response
      try {
        resposta = await enviar(url, { method: 'PUT', headers: { 'content-type': arquivo.type }, body: arquivo })
      } catch {
        throw new ApiError('ERR_OFFLINE', 0)
      }
      if (!resposta.ok) throw new ApiError('ERR_ARQUIVO_INVALIDO', resposta.status)
    },
    compromissos: () => itens('/compromissos'),
    salvarCompromisso: (dados, compromissoId) =>
      compromissoId
        ? api.put(`${base}/compromissos/${id(compromissoId)}`, dados, chave)
        : api.post(`${base}/compromissos`, dados, chave),
    ofertas: () => itens('/ofertas-ebd'),
    confirmarOferta: (ofertaId, valor_centavos) =>
      api.post(`${base}/ofertas-ebd/${id(ofertaId)}/confirmacao`, { valor_centavos }, chave),
    contribuintes: () => listarPessoas(api),
  }
}

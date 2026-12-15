import type { ApiClient, Page } from '@/shared/http/apiClient'
import { enviarArquivo } from '@/shared/http/enviarArquivo'

export type SituacaoComunicado = 'RASCUNHO' | 'PUBLICADO' | 'AGENDADO' | 'EXPIRADO' | 'RETIRADO'

export interface Comunicado {
  id: string
  titulo: string
  conteudo: string
  data_publicacao: string | null
  validade: string | null
  situacao: SituacaoComunicado
  novo: boolean
  /** Somente para quem gerencia. */
  imagem_key?: string
  /** Somente no detalhe. */
  imagem_url?: string
}

export interface DadosComunicado {
  titulo: string
  conteudo: string
  data_publicacao: string | null
  validade: string | null
  imagem_key: string | null
}

export interface ComunicadosRepository {
  listar(page: number): Promise<Page<Comunicado>>
  obter(id: string): Promise<Comunicado>
  criar(dados: DadosComunicado, publicar: boolean): Promise<{ id: string }>
  atualizar(id: string, dados: DadosComunicado): Promise<unknown>
  publicar(id: string): Promise<unknown>
  retirar(id: string): Promise<unknown>
  urlImagem(contentType: string, tamanho: number): Promise<{ key: string; url: string }>
  enviarImagem(url: string, arquivo: Blob): Promise<void>
}

export function createComunicadosRepository(api: ApiClient, enviar?: typeof fetch): ComunicadosRepository {
  const rota = (id: string) => `/comunicados/${encodeURIComponent(id)}`
  const chave = { idempotencyKey: true }
  return {
    listar: (page) => api.get('/comunicados', { page }),
    obter: (id) => api.get(rota(id)),
    criar: (dados, publicar) => api.post('/comunicados', { ...dados, publicar }, chave),
    atualizar: (id, dados) => api.put(rota(id), dados, chave),
    publicar: (id) => api.post(`${rota(id)}/publicacao`, undefined, chave),
    retirar: (id) => api.post(`${rota(id)}/retirada`, undefined, chave),
    urlImagem: (content_type, tamanho_bytes) =>
      api.post('/comunicados/imagens/url-upload', { content_type, tamanho_bytes }),
    enviarImagem: (url, arquivo) => enviarArquivo(url, arquivo, enviar),
  }
}

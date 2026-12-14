import type { Comunicado, DadosComunicado, SituacaoComunicado } from '../repository/comunicados.repository'

export const TIPOS_IMAGEM = ['image/png', 'image/jpeg', 'image/webp']
export const MAX_IMAGEM_BYTES = 2 * 1024 * 1024

export interface FormularioComunicado {
  titulo: string
  conteudo: string
  data_publicacao: string
  validade: string
  imagem_key: string
}

export const formularioVazio = (): FormularioComunicado => ({
  titulo: '',
  conteudo: '',
  data_publicacao: '',
  validade: '',
  imagem_key: '',
})

export function formularioDe(comunicado: Comunicado): FormularioComunicado {
  return {
    titulo: comunicado.titulo,
    conteudo: comunicado.conteudo,
    data_publicacao: comunicado.data_publicacao ?? '',
    validade: comunicado.validade ?? '',
    imagem_key: comunicado.imagem_key ?? '',
  }
}

export function dadosDe(form: FormularioComunicado, imagemKey = form.imagem_key): DadosComunicado {
  return {
    titulo: form.titulo.trim(),
    conteudo: form.conteudo.trim(),
    data_publicacao: form.data_publicacao || null,
    validade: form.validade || null,
    imagem_key: imagemKey || null,
  }
}

/** Erros por campo antes de enviar; o servidor repete as mesmas regras. */
export function validar(form: FormularioComunicado, arquivo: Blob | null, hoje: string): Record<string, string> {
  const erros: Record<string, string> = {}
  if (form.titulo.trim().length < 3) erros.titulo = 'errors.ERR_TITULO_INVALIDO'
  if (!form.conteudo.trim()) erros.conteudo = 'errors.ERR_CONTEUDO_INVALIDO'
  if (form.validade && form.validade < (form.data_publicacao || hoje)) erros.validade = 'errors.ERR_VALIDADE_INVALIDA'
  if (arquivo && !TIPOS_IMAGEM.includes(arquivo.type)) erros.imagem = 'errors.ERR_IMAGEM_TIPO'
  else if (arquivo && (arquivo.size < 1 || arquivo.size > MAX_IMAGEM_BYTES)) erros.imagem = 'errors.ERR_IMAGEM_TAMANHO'
  return erros
}

export const tomDaSituacao = (situacao: SituacaoComunicado) =>
  (({ PUBLICADO: 'success', AGENDADO: 'warning', RASCUNHO: 'neutral', EXPIRADO: 'neutral', RETIRADO: 'danger' }) as const)[
    situacao
  ]

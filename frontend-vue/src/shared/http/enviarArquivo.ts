import { ApiError } from './apiError'

/** Envia os bytes direto ao storage pela URL assinada. */
export async function enviarArquivo(url: string, arquivo: Blob, enviar: typeof fetch = (e, o) => fetch(e, o)) {
  let resposta: Response
  try {
    resposta = await enviar(url, { method: 'PUT', headers: { 'content-type': arquivo.type }, body: arquivo })
  } catch {
    throw new ApiError('ERR_OFFLINE', 0)
  }
  if (!resposta.ok) throw new ApiError('ERR_ARQUIVO_INVALIDO', resposta.status)
}

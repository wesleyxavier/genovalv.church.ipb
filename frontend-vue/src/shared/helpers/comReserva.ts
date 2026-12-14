import { ApiError, isRetriable } from '@/shared/http/apiError'

/** Só a falta de rede ou do servidor autoriza usar os dados do aparelho. */
export async function comReserva<T>(online: boolean, servidor: () => Promise<T>, aparelho: () => Promise<T>): Promise<T> {
  if (!online) return aparelho()
  try {
    return await servidor()
  } catch (erro) {
    if (!(erro instanceof ApiError) || !isRetriable(erro) || erro.status === 401) throw erro
    return aparelho()
  }
}

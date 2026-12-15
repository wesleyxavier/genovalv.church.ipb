import type { Perfil } from '@/shared/session/session'
import type { ApiClient, Page } from './apiClient'

/** Membro ativo, para escolher professor, líder ou participante. */
export interface Pessoa {
  id: string
  nome_completo: string
  perfil: Perfil
}

const TAMANHO = 100

/** Todos os membros ativos que o usuário pode listar. */
export async function listarPessoas(api: ApiClient): Promise<Pessoa[]> {
  const todas: Pessoa[] = []
  for (let page = 1; ; page++) {
    const resposta = await api.get<Page<Pessoa>>('/membros', { situacao: 'ativos', page, page_size: TAMANHO })
    todas.push(...resposta.items)
    if (!resposta.items.length || todas.length >= resposta.total) return todas
  }
}

import type { Pessoa } from '@/shared/http/pessoas'

const semAcento = (texto: string) => texto.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()

/** Quem casa com a busca (ao menos 2 letras), ignorando acentos e quem já está na lista. */
export function buscarPorNome(pessoas: Pessoa[], ignorar: Set<string>, busca: string, limite = 8): Pessoa[] {
  const termo = semAcento(busca.trim())
  if (termo.length < 2) return []
  return pessoas.filter((p) => !ignorar.has(p.id) && semAcento(p.nome_completo).includes(termo)).slice(0, limite)
}

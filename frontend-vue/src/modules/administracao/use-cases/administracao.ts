import type { Perfil } from '@/shared/session/session'

export const PERFIS: readonly Perfil[] = [
  'Admin',
  'Secretaria',
  'Tesouraria',
  'ProfessorEBD',
  'LiderCelula',
  'LiderMinisterio',
  'Membro',
]

export const PERIODOS = ['7', '30', '90', '365'] as const

export const TAMANHO_PAGINA = 20

/** Os 12 meses até o atual, do mais recente para o mais antigo, em `YYYY-MM`. */
export function ultimosMeses(hoje: string, quantidade = 12): string[] {
  const [ano, mes] = hoje.split('-').map(Number)
  return Array.from({ length: quantidade }, (_, i) =>
    new Date(Date.UTC(ano!, mes! - 1 - i, 1, 12)).toISOString().slice(0, 7),
  )
}

/** `2026-12` para "Dezembro/2026". */
export function rotuloDoMes(mes: string): string {
  const [ano] = mes.split('-')
  const nome = new Intl.DateTimeFormat('pt-BR', { month: 'long', timeZone: 'UTC' }).format(
    new Date(`${mes}-15T12:00:00Z`),
  )
  return `${nome.charAt(0).toUpperCase()}${nome.slice(1)}/${ano}`
}

/** Texto da ação no histórico; código sem tradução aparece como está. */
export function textoDaAcao(acao: string, t: (chave: string) => string, te: (chave: string) => boolean): string {
  const chave = `administracao.acoes.${acao}`
  return te(chave) ? t(chave) : acao
}

export function validarIgreja(dados: { nome: string }): Record<string, string> {
  const tamanho = dados.nome.trim().length
  return tamanho < 2 || tamanho > 120 ? { nome: 'errors.ERR_IGREJA_NOME_INVALIDO' } : {}
}

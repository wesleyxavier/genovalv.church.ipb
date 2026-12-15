/** Regras puras das células: formulários, líderes e data da reunião. */
import type { Pessoa } from '@/shared/http/pessoas'
import type { DadosCelula, DadosReuniao, Reuniao } from '../repository/celulas.repository'

export const celulaVazia = (): DadosCelula => ({
  nome: '',
  lider_id: '',
  anfitriao_nome: '',
  dia_semana: 3,
  horario: '20:00',
  ativa: true,
})

export function validarCelula(dados: DadosCelula): Record<string, string> {
  const erros: Record<string, string> = {}
  if (dados.nome.trim().length < 2) erros.nome = 'errors.ERR_CELULA_NOME_INVALIDO'
  if (!dados.lider_id) erros.lider_id = 'errors.ERR_LIDER_INVALIDO'
  if (dados.anfitriao_nome.trim().length < 2) erros.anfitriao_nome = 'errors.ERR_ANFITRIAO_INVALIDO'
  if (!dados.horario) erros.horario = 'errors.ERR_HORARIO_INVALIDO'
  return erros
}

/** Quem tem o perfil de líder de célula aparece primeiro. */
export function ordenarLideres(pessoas: Pessoa[]): Pessoa[] {
  const peso = (p: Pessoa) => (p.perfil === 'LiderCelula' ? 0 : 1)
  return [...pessoas].sort((a, b) => peso(a) - peso(b) || a.nome_completo.localeCompare(b.nome_completo, 'pt-BR'))
}

/** Última data (até hoje) que cai no dia de encontro da célula: a sugestão do registro. */
export function ultimoEncontro(diaSemana: number, hoje: string): string {
  const data = new Date(`${hoje}T12:00:00Z`)
  data.setUTCDate(data.getUTCDate() - ((data.getUTCDay() - diaSemana + 7) % 7))
  return data.toISOString().slice(0, 10)
}

export const reuniaoVazia = (data: string): DadosReuniao => ({
  data_reuniao: data,
  presentes_qtd: 0,
  visitantes_qtd: 0,
  oferta_centavos: 0,
  pedidos_oracao: '',
})

/** Formulário preenchido com a reunião já registrada na data, se houver. */
export function reuniaoNaData(reunioes: Reuniao[], data: string): { id: string | null; dados: DadosReuniao } {
  const reuniao = reunioes.find((r) => r.data_reuniao === data)
  if (!reuniao) return { id: null, dados: reuniaoVazia(data) }
  const { id, ...dados } = reuniao
  return { id, dados: { ...dados, pedidos_oracao: dados.pedidos_oracao ?? '' } }
}

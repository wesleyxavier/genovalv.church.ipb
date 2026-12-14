/** Regras puras das escalas: agrupamento, formulários e opções de pessoas. */
import type { Candidato, DadosCulto, DadosItem, ItemEscala } from '../repository/escalas.repository'

export interface Grupo {
  ministerio: string
  itens: ItemEscala[]
}

/** Itens já chegam ordenados por ministério; agrupa sem diferenciar maiúsculas. */
export function porMinisterio(itens: ItemEscala[]): Grupo[] {
  const grupos: Grupo[] = []
  for (const item of itens) {
    const ultimo = grupos.at(-1)
    if (ultimo && ultimo.ministerio.toLowerCase() === item.ministerio.toLowerCase()) ultimo.itens.push(item)
    else grupos.push({ ministerio: item.ministerio, itens: [item] })
  }
  return grupos
}

export const cultoVazio = (): DadosCulto => ({ titulo: '', data_culto: '', horario_inicio: '', horario_fim: '' })

export function validarCulto(dados: DadosCulto): Record<string, string> {
  const erros: Record<string, string> = {}
  if (dados.titulo.trim().length < 3) erros.titulo = 'errors.ERR_CULTO_TITULO_INVALIDO'
  if (!dados.data_culto) erros.data_culto = 'errors.ERR_DATA_CULTO_INVALIDA'
  if (!dados.horario_inicio) erros.horario_inicio = 'errors.ERR_HORARIO_INVALIDO'
  if (!dados.horario_fim) erros.horario_fim = 'errors.ERR_HORARIO_INVALIDO'
  else if (dados.horario_fim <= dados.horario_inicio) erros.horario_fim = 'errors.ERR_HORARIO_FIM_INVALIDO'
  return erros
}

export const itemVazio = (): DadosItem => ({ ministerio: '', funcao: '', membro_id: '' })

export function validarItem(dados: DadosItem): Record<string, string> {
  const erros: Record<string, string> = {}
  if (dados.ministerio.trim().length < 2) erros.ministerio = 'errors.ERR_MINISTERIO_INVALIDO'
  if (dados.funcao.trim().length < 2) erros.funcao = 'errors.ERR_FUNCAO_INVALIDA'
  if (!dados.membro_id) erros.membro_id = 'errors.ERR_ESCALADO_INVALIDO'
  return erros
}

/** Equipe do ministério primeiro: é quem costuma ser escalado. */
export function separarCandidatos(candidatos: Candidato[]): { equipe: Candidato[]; outros: Candidato[] } {
  return { equipe: candidatos.filter((c) => c.equipe), outros: candidatos.filter((c) => !c.equipe) }
}

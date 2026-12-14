/** Regras puras da chamada: LWW por campo e por presença, envio, valores e datas. */
import type { Aluno, Chamada, Marcado } from '../repository/ebd.repository'

/** Instante da marcação nunca feita: perde para qualquer marcação real. */
export const EPOCA = '1970-01-01T00:00:00.000Z'

export const CONTADORES = ['visitantes_qtd', 'biblias_qtd', 'revistas_qtd'] as const
export const CAMPOS = [...CONTADORES, 'oferta_centavos'] as const
export type Campo = (typeof CAMPOS)[number]

const MAX_CONTADOR = 10_000

export function chamadaVazia(classeId: string, data: string): Chamada {
  const vazio = (): Marcado => ({ valor: 0, updated_at: null })
  return {
    classe_id: classeId,
    data_aula: data,
    registrada: false,
    visitantes_qtd: vazio(),
    biblias_qtd: vazio(),
    revistas_qtd: vazio(),
    oferta_centavos: vazio(),
    oferta_status: null,
    presencas: [],
  }
}

const tempo = (instante: string | null) => (instante ? Date.parse(instante) : -1)

/** Sobrepõe a `base` o que a `local` tem de estritamente mais novo (empate mantém a base). */
export function mesclar(base: Chamada, local: Chamada | null): Chamada {
  if (!local) return base
  const resultado: Chamada = { ...base, presencas: [...base.presencas] }
  for (const campo of CAMPOS) {
    if (campo === 'oferta_centavos' && base.oferta_status === 'CONFIRMADA') continue
    if (tempo(local[campo].updated_at) > tempo(base[campo].updated_at)) resultado[campo] = local[campo]
  }
  for (const presenca of local.presencas) {
    const i = resultado.presencas.findIndex((p) => p.membro_id === presenca.membro_id)
    if (i < 0) resultado.presencas.push(presenca)
    else if (tempo(presenca.updated_at) > tempo(resultado.presencas[i]!.updated_at)) resultado.presencas[i] = presenca
  }
  return resultado
}

/**
 * Instante de uma alteração. Fica sempre depois do valor que o usuário viu, mesmo que o
 * relógio do aparelho esteja atrasado; o servidor limita o que estiver no futuro.
 */
export function proximoInstante(anterior: string | null, agora: Date): string {
  return new Date(Math.max(agora.getTime(), tempo(anterior) + 1)).toISOString()
}

export function presenteEm(chamada: Chamada, membroId: string): boolean {
  return chamada.presencas.some((p) => p.membro_id === membroId && p.presente)
}

export function contarPresentes(chamada: Chamada, alunos: Aluno[]): number {
  return alunos.filter((a) => presenteEm(chamada, a.membro_id)).length
}

export function marcarPresenca(chamada: Chamada, membroId: string, presente: boolean, agora: Date): Chamada {
  const anterior = chamada.presencas.find((p) => p.membro_id === membroId)
  const presenca = { membro_id: membroId, presente, updated_at: proximoInstante(anterior?.updated_at ?? null, agora) }
  return { ...chamada, presencas: [...chamada.presencas.filter((p) => p.membro_id !== membroId), presenca] }
}

export function definirValor(chamada: Chamada, campo: Campo, valor: number, agora: Date): Chamada {
  const limite = campo === 'oferta_centavos' ? Number.MAX_SAFE_INTEGER : MAX_CONTADOR
  const novo = Math.min(Math.max(Math.trunc(valor), 0), limite)
  if (novo === chamada[campo].valor) return chamada
  return { ...chamada, [campo]: { valor: novo, updated_at: proximoInstante(chamada[campo].updated_at, agora) } }
}

/**
 * Corpo do `PUT`: retrato completo, com o instante de cada valor. Aluno nunca marcado vai
 * como ausente na `EPOCA`; campo nunca informado não vai.
 */
export function montarEnvio(chamada: Chamada, alunos: Aluno[]): Record<string, unknown> {
  const presencas = alunos.map(({ membro_id }) => {
    const p = chamada.presencas.find((x) => x.membro_id === membro_id)
    return { membro_id, presente: p?.presente ?? false, updated_at: p?.updated_at ?? EPOCA }
  })
  const campos = CAMPOS.filter((c) => chamada[c].updated_at).map((c) => [c, chamada[c]])
  return { presencas, ...Object.fromEntries(campos) }
}

/** `"12"`, `"12,5"` ou `"1.234,56"` em centavos; vazio é zero; inválido é `null`. */
export function paraCentavos(texto: string): number | null {
  const limpo = texto.replace(/R\$|\s/g, '')
  if (!limpo) return 0
  if (!/^(\d{1,3}(\.\d{3})+|\d+)([,.]\d{1,2})?$/.test(limpo)) return null
  const [, inteiro, decimal = ''] = /^(.*?)(?:[,.](\d{1,2}))?$/.exec(limpo)!
  const centavos = Number(inteiro!.replace(/\./g, '')) * 100 + Number(decimal.padEnd(2, '0'))
  return Number.isSafeInteger(centavos) ? centavos : null
}

export function centavosParaTexto(centavos: number): string {
  return centavos ? (centavos / 100).toFixed(2).replace('.', ',') : ''
}

/** Data civil da igreja (America/Sao_Paulo). */
export function dataDeHoje(agora: Date): string {
  return new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' }).format(agora)
}

export function caminhoChamada(classeId: string, data: string): string {
  return `/ebd/classes/${encodeURIComponent(classeId)}/chamadas/${data}`
}

export function lerCaminho(path: string): { classeId: string; data: string } | null {
  const partes = /^\/ebd\/classes\/([^/]+)\/chamadas\/(\d{4}-\d{2}-\d{2})$/.exec(path)
  return partes ? { classeId: decodeURIComponent(partes[1]!), data: partes[2]! } : null
}

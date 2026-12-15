import { formatarData } from '@/shared/helpers/format'
import type { Evento } from '../repository/eventos.repository'

/** Datas civis: os cálculos usam UTC ao meio-dia para o fuso do aparelho não interferir. */
const meioDia = (data: string) => new Date(`${data}T12:00:00Z`)
const civil = (data: Date) => data.toISOString().slice(0, 10)
const formatar = (data: string, opcoes: Intl.DateTimeFormatOptions) =>
  new Intl.DateTimeFormat('pt-BR', { ...opcoes, timeZone: 'UTC' }).format(meioDia(data))
const maiuscula = (texto: string) => texto.charAt(0).toUpperCase() + texto.slice(1)

export const diaDe = (instante: string) => instante.slice(0, 10)
export const horaDe = (instante: string) => instante.slice(11, 16)
/** `19:30` para `19h30`. */
export const horaCurta = (instante: string) => horaDe(instante).replace(':', 'h')

export function somarMes(mes: string, quantidade: number): string {
  const [ano, numero] = mes.split('-').map(Number)
  return civil(new Date(Date.UTC(ano!, numero! - 1 + quantidade, 1, 12))).slice(0, 7)
}

/** "Dezembro 2026". */
export function tituloDoMes(mes: string): string {
  return maiuscula(formatar(`${mes}-01`, { month: 'long', year: 'numeric' }).replace(' de ', ' '))
}

/** "Quinta-feira, 17 de dezembro de 2026". */
export const dataPorExtenso = (data: string) => maiuscula(formatar(data, { dateStyle: 'full' }))

/** "17 de dezembro". */
export const diaEMes = (data: string) => formatar(data, { day: 'numeric', month: 'long' })

export interface Dia {
  data: string
  dia: number
  noMes: boolean
}

/** Semanas completas, de domingo a sábado, que cobrem o mês. */
export function grade(mes: string): Dia[][] {
  const cursor = meioDia(`${mes}-01`)
  cursor.setUTCDate(1 - cursor.getUTCDay())
  const semanas: Dia[][] = []
  do {
    const semana: Dia[] = []
    for (let i = 0; i < 7; i++) {
      const data = civil(cursor)
      semana.push({ data, dia: cursor.getUTCDate(), noMes: data.startsWith(mes) })
      cursor.setUTCDate(cursor.getUTCDate() + 1)
    }
    semanas.push(semana)
  } while (civil(cursor).startsWith(mes))
  return semanas
}

/** Um evento de vários dias aparece em cada um deles. */
export function eventosDoDia(eventos: Evento[], data: string): Evento[] {
  return eventos.filter((e) => diaDe(e.inicio) <= data && data <= diaDe(e.fim))
}

/** "20/12/2026 • 19h30". */
export const quando = (evento: Evento) => `${formatarData(diaDe(evento.inicio))} • ${horaCurta(evento.inicio)}`

/** Horário do detalhe; com mais de um dia, mostra a data do término. */
export function horario(evento: Evento): string {
  const [inicio, fim] = [horaCurta(evento.inicio), horaCurta(evento.fim)]
  if (diaDe(evento.inicio) === diaDe(evento.fim)) return inicio === fim ? inicio : `${inicio} – ${fim}`
  return `${inicio} – ${formatarData(diaDe(evento.fim))} • ${fim}`
}

export type SituacaoInscricao = 'CONFIRMADA' | 'CANCELADO' | 'ENCERRADO'

export function situacaoDaInscricao(evento: Evento): SituacaoInscricao {
  if (evento.estado === 'CANCELADO') return 'CANCELADO'
  return evento.encerrado ? 'ENCERRADO' : 'CONFIRMADA'
}

export const tomDoEstado = (estado: Evento['estado']) =>
  (({ PUBLICADO: 'success', RASCUNHO: 'neutral', CANCELADO: 'danger' }) as const)[estado]

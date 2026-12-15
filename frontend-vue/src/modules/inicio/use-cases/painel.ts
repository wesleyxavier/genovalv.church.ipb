import type { MenuItem } from '@/shared/types/module'
import type { Aviso, TipoTarefa } from '../repository/painel.repository'

/** Destinos que já têm cartão próprio no painel do membro. */
const COM_CARTAO = new Set(['/', '/perfil', '/comunicados', '/eventos'])

const meioDia = (data: string) => new Date(`${data}T12:00:00Z`)
const formatar = (data: string, opcoes: Intl.DateTimeFormatOptions) =>
  new Intl.DateTimeFormat('pt-BR', { ...opcoes, timeZone: 'UTC' }).format(meioDia(data))
const maiuscula = (texto: string) => texto.charAt(0).toUpperCase() + texto.slice(1)

export const contarNovos = (avisos: Aviso[]) => avisos.filter((a) => a.novo).length

export const outrosModulos = (atalhos: MenuItem[]) => atalhos.filter((item) => !COM_CARTAO.has(item.to))

/** `2026-12-17T19:30` para "Qui • 17/12 • 19h30". */
export function quandoCurto(instante: string): string {
  const data = instante.slice(0, 10)
  const semana = maiuscula(formatar(data, { weekday: 'short' }).replace('.', ''))
  return `${semana} • ${formatar(data, { day: '2-digit', month: '2-digit' })} • ${instante.slice(11, 16).replace(':', 'h')}`
}

/** "Sexta", "Sábado". */
export const diaDaSemana = (data: string) => maiuscula(formatar(data, { weekday: 'long' }).replace('-feira', ''))

/** Dia com dois dígitos, para o selo do aniversariante. */
export const diaDoMes = (data: string) => data.slice(8, 10)

/** 1 a 12 para "Janeiro"… */
export const nomeDoMes = (mes: number) =>
  maiuscula(formatar(`2026-${String(mes).padStart(2, '0')}-01`, { month: 'long' }))

export const MESES = Array.from({ length: 12 }, (_, i) => i + 1)

const DESTINOS: Record<TipoTarefa, { to: string; tom: string }> = {
  COMUNICADOS_RASCUNHO: { to: '/comunicados', tom: 'border-accent' },
  EVENTOS_RASCUNHO: { to: '/eventos', tom: 'border-line-strong' },
  CONVITES_SEM_USO: { to: '/usuarios', tom: 'border-gold' },
  AVISO_DA_SEMANA: { to: '/comunicados/novo', tom: 'border-danger' },
}

/** Tela de cada tarefa. Sem acesso a Usuários, o convite é reenviado pela ficha do membro. */
export function destinoDaTarefa(tipo: TipoTarefa, pode: (acao: string) => boolean) {
  const destino = DESTINOS[tipo]
  if (tipo === 'CONVITES_SEM_USO' && !pode('UsuarioGerenciar')) return { ...destino, to: '/membros' }
  return destino
}

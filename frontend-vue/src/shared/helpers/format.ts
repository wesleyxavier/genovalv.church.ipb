const FUSO = 'America/Sao_Paulo'

/** Centavos inteiros para `R$ 1.234,56`. */
export function formatarCentavos(centavos: number): string {
  return new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' }).format(centavos / 100)
}

/** `YYYY-MM-DD` para `DD/MM/YYYY`, sem conversão de fuso. */
export function formatarData(data: string): string {
  const [ano, mes, dia] = data.split('-')
  return dia && mes && ano ? `${dia}/${mes}/${ano}` : ''
}

/** Instante UTC ISO-8601 para data e hora no fuso da igreja. */
export function formatarDataHora(instante: string): string {
  const data = new Date(instante)
  if (Number.isNaN(data.getTime())) return ''
  return new Intl.DateTimeFormat('pt-BR', {
    dateStyle: 'short',
    timeStyle: 'short',
    timeZone: FUSO,
  }).format(data)
}

/** Até duas iniciais: primeiro e último nome. */
export function iniciais(nome: string): string {
  const partes = nome.trim().split(/\s+/).filter(Boolean)
  const primeira = partes[0]?.[0] ?? ''
  const ultima = partes.length > 1 ? partes[partes.length - 1]![0] : ''
  return `${primeira}${ultima}`.toUpperCase()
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

/** `YYYY-MM-DD` para "domingo, 20/12". */
export function formatarDiaData(data: string): string {
  const instante = new Date(`${data}T12:00:00Z`)
  if (Number.isNaN(instante.getTime())) return ''
  return new Intl.DateTimeFormat('pt-BR', { weekday: 'long', day: '2-digit', month: '2-digit', timeZone: 'UTC' }).format(
    instante,
  )
}

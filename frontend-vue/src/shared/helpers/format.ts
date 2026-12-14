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

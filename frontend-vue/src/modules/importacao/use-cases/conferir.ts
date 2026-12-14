/**
 * Relatório prévio: linhas válidas e rejeitadas. Espelha as regras do domínio no servidor,
 * que continua sendo a autoridade e revalida tudo.
 */
import { paraCentavos } from '@/shared/helpers/format'
import type { Tabela } from './ler-arquivo'
import type { Conferencia, Contexto, Problema, Registro, Tipo } from './tipos'

const iso = (data: Date) => (Number.isNaN(data.getTime()) ? 'invalida' : data.toISOString().slice(0, 10))
const texto = (celula: unknown) => (celula instanceof Date ? iso(celula) : String(celula ?? '').trim())
const normalizado = (celula: unknown) => texto(celula).replace(/\s+/g, ' ')
const tamanho = (valor: string, min: number, max: number) => [...valor].length >= min && [...valor].length <= max

/** Data de célula, `AAAA-MM-DD` ou `DD/MM/AAAA` em `YYYY-MM-DD`; inválida ou futura é `null`. */
export function paraData(celula: unknown, hoje: string): string | null {
  const valor = texto(celula)
  const br = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(valor)
  const data = br ? `${br[3]}-${br[2]!.padStart(2, '0')}-${br[1]!.padStart(2, '0')}` : valor
  if (!/^\d{4}-\d{2}-\d{2}$/.test(data)) return null
  // `2026-02-30` "transborda" para março: só vale se a data voltar igual.
  return iso(new Date(`${data}T00:00:00Z`)) === data && data <= hoje ? data : null
}

/** Célula de data, `AAAA-MM` ou `MM/AAAA` em `YYYY-MM`. */
export function paraCompetencia(celula: unknown): string | null {
  const valor = texto(celula)
  const br = /^(\d{1,2})\/(\d{4})$/.exec(valor)
  const iguais = br ? `${br[2]}-${br[1]!.padStart(2, '0')}` : valor
  const partes = /^(\d{4})-(0[1-9]|1[0-2])(-\d{2})?$/.exec(iguais)
  return partes ? `${partes[1]}-${partes[2]}` : null
}

/** Valor em reais (número da planilha ou texto) em centavos positivos. */
export function paraValor(celula: unknown): number | null {
  if (typeof celula === 'number') {
    const centavos = Math.round(celula * 100)
    const exato = Math.abs(celula * 100 - centavos) < 1e-6
    return exato && centavos > 0 && Number.isSafeInteger(centavos) ? centavos : null
  }
  return paraCentavos(texto(celula)) || null
}

/** CPF com dígitos verificadores; célula numérica perde os zeros à esquerda. */
export function paraCpf(celula: unknown): string | null {
  const valor = typeof celula === 'number' ? String(celula).padStart(11, '0') : texto(celula)
  const digitos = valor.replace(/[.\- ]/g, '')
  if (!/^\d{11}$/.test(digitos) || /^(\d)\1{10}$/.test(digitos)) return null
  const verificador = (posicao: number) => {
    const soma = [...digitos.slice(0, posicao)].reduce((acc, d, i) => acc + Number(d) * (posicao + 1 - i), 0)
    return ((soma * 10) % 11) % 10
  }
  return [9, 10].every((p) => verificador(p) === Number(digitos[p])) ? digitos : null
}

function emailValido(valor: string): boolean {
  return valor.length <= 120 && /^[^\s@]+@[^\s@.]+\.[^\s@]+$/.test(valor)
}

function telefoneValido(valor: string): boolean {
  const digitos = valor.replace(/\D/g, '').length
  return /^[\d ()+-]*$/.test(valor) && digitos >= 10 && digitos <= 13
}

interface Linha {
  registro: Registro
  rotulo: string
  /** Chave que não pode se repetir no arquivo. */
  unica: string
  problemas: Problema[]
}

type Celulas = Record<string, unknown>

function membro(linha: number, c: Celulas, { hoje }: Contexto): Linha {
  const problemas: Problema[] = []
  const invalido = (campo: string, codigo: string) => problemas.push({ campo, codigo })
  const registro: Registro = { linha }
  /** Copia o campo opcional preenchido, ou aponta o problema. */
  const opcional = (campo: string, codigo: string, converter: (valor: string) => string | null) => {
    const valor = texto(c[campo])
    if (!valor) return
    const convertido = converter(valor)
    if (convertido === null) invalido(campo, codigo)
    else registro[campo] = convertido
  }

  const nome = normalizado(c.nome_completo)
  if (!tamanho(nome, 3, 120)) invalido('nome_completo', 'ERR_NOME_INVALIDO')
  registro.nome_completo = nome
  opcional('nome_exibicao', 'ERR_NOME_EXIBICAO_INVALIDO', () => {
    const exibicao = normalizado(c.nome_exibicao)
    return tamanho(exibicao, 2, 60) ? exibicao : null
  })
  opcional('cpf', 'ERR_CPF_INVALIDO', () => paraCpf(c.cpf))
  opcional('telefone', 'ERR_TELEFONE_INVALIDO', (v) => (telefoneValido(v) ? v : null))
  opcional('email', 'ERR_EMAIL_INVALIDO', (v) => (emailValido(v) ? v : null))
  opcional('data_batismo', 'ERR_DATA_BATISMO_INVALIDA', () => paraData(c.data_batismo, hoje))
  opcional('vinculo', 'ERR_VINCULO_INVALIDO', (v) =>
    ['MEMBRO', 'CONGREGADO', 'VISITANTE'].includes(v.toUpperCase()) ? v.toUpperCase() : null,
  )
  if (!texto(c.consentimento_em)) invalido('consentimento_em', 'ERR_CONSENTIMENTO_OBRIGATORIO')
  else opcional('consentimento_em', 'ERR_CONSENTIMENTO_INVALIDO', () => paraData(c.consentimento_em, hoje))

  return { registro, rotulo: nome, unica: String(registro.cpf ?? ''), problemas }
}

function saldo(linha: number, c: Celulas, { hoje, fundos }: Contexto): Linha {
  const problemas: Problema[] = []
  const invalido = (campo: string, codigo: string) => problemas.push({ campo, codigo })

  const fundo = texto(c.fundo).toUpperCase()
  if (!fundos.includes(fundo)) invalido('fundo', 'ERR_FUNDO_INVALIDO')
  const competencia = paraCompetencia(c.competencia)
  if (!competencia) invalido('competencia', 'ERR_COMPETENCIA_INVALIDA')
  else if (competencia > hoje.slice(0, 7)) invalido('competencia', 'ERR_COMPETENCIA_FUTURA')
  const valor = paraValor(c.valor)
  if (!valor) invalido('valor', 'ERR_VALOR_INVALIDO')
  const descricao = normalizado(c.descricao)
  if (descricao && !tamanho(descricao, 3, 250)) invalido('descricao', 'ERR_DESCRICAO_INVALIDA')

  const registro: Registro = {
    linha,
    fundo,
    competencia: competencia ?? '',
    valor_centavos: valor ?? 0,
    ...(descricao && { descricao }),
  }
  const rotulo = [fundo, competencia].filter(Boolean).join(' ')
  return { registro, rotulo, unica: rotulo, problemas }
}

export function conferir(tipo: Tipo, tabela: Tabela, contexto: Contexto): Omit<Conferencia, 'hash'> {
  const validar = tipo === 'MEMBROS' ? membro : saldo
  const repetida: Problema =
    tipo === 'MEMBROS'
      ? { campo: 'cpf', codigo: 'ERR_CPF_REPETIDO_ARQUIVO' }
      : { campo: 'competencia', codigo: 'ERR_SALDO_REPETIDO_ARQUIVO' }
  const vistos = new Set<string>()
  const conferencia: Omit<Conferencia, 'hash'> = {
    tipo,
    total: tabela.linhas.length,
    registros: [],
    rejeitadas: [],
  }
  for (const { linha, celulas } of tabela.linhas) {
    const { registro, rotulo, unica, problemas } = validar(linha, celulas, contexto)
    // Só a primeira ocorrência válida segue; as demais são apontadas no relatório.
    if (!problemas.length && unica) {
      if (vistos.has(unica)) problemas.push(repetida)
      else vistos.add(unica)
    }
    if (problemas.length) conferencia.rejeitadas.push({ linha, rotulo, problemas })
    else conferencia.registros.push(registro)
  }
  return conferencia
}

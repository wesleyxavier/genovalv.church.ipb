/** Regras puras do financeiro: competência, formulários, comprovante e rótulos. */
import { centavosParaTexto, dataDeHoje, paraCentavos } from '@/shared/helpers/format'
import type { Tradutor } from '@/shared/types/tradutor'
import type {
  Compromisso,
  DadosCompromisso,
  FinanceiroRepository,
  Lancamento,
  NovoLancamento,
} from '../repository/financeiro.repository'

export const TIPOS_COMPROVANTE = ['application/pdf', 'image/jpeg', 'image/png']
export const MAX_COMPROVANTE_BYTES = 5 * 1024 * 1024

export const CATEGORIAS = {
  ENTRADA: ['Dízimo', 'Oferta', 'Oferta missionária', 'Doação', 'Campanha'],
  SAIDA: ['Água e energia', 'Manutenção', 'Material', 'Repasse missionário', 'Ação social'],
} as const

/** Mês corrente da igreja, `YYYY-MM`. */
export const competenciaDe = (agora: Date) => dataDeHoje(agora).slice(0, 7)

/** `2026-12` para "dezembro de 2026". */
export function formatarCompetencia(competencia: string): string {
  const data = new Date(`${competencia}-15T12:00:00Z`)
  if (Number.isNaN(data.getTime())) return ''
  return new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(data)
}

/** Categorias geradas pelo sistema ganham nome legível; as demais são o texto digitado. */
export function rotuloCategoria(categoria: string, tr: Tradutor): string {
  const chave = `financeiro.categorias.${categoria}`
  return tr.te(chave) ? tr.t(chave) : categoria
}

/** Efeito no caixa: entrada soma, saída subtrai e o estorno inverte o original. */
export function valorComSinal(l: Pick<Lancamento, 'tipo' | 'tipo_original' | 'valor_centavos'>): number {
  const soma = l.tipo === 'ENTRADA' || l.tipo_original === 'SAIDA'
  return soma ? l.valor_centavos : -l.valor_centavos
}

export interface FormLancamento {
  tipo: 'ENTRADA' | 'SAIDA'
  valorTexto: string
  fundo_id: string
  categoria: string
  descricao: string
  competencia: string
  membro_id: string
}

export const lancamentoVazio = (tipo: 'ENTRADA' | 'SAIDA', competencia: string): FormLancamento => ({
  tipo,
  valorTexto: '',
  fundo_id: '',
  categoria: '',
  descricao: '',
  competencia,
  membro_id: '',
})

export function validarArquivo(arquivo: Blob | null): string | null {
  if (!arquivo) return null
  if (!TIPOS_COMPROVANTE.includes(arquivo.type)) return 'errors.ERR_COMPROVANTE_TIPO'
  if (!arquivo.size || arquivo.size > MAX_COMPROVANTE_BYTES) return 'errors.ERR_COMPROVANTE_TAMANHO'
  return null
}

export function validarLancamento(form: FormLancamento, arquivo: Blob | null, mesAtual: string): Record<string, string> {
  const erros: Record<string, string> = {}
  if (!paraCentavos(form.valorTexto)) erros.valor_centavos = 'financeiro.form.valorInvalido'
  if (!form.fundo_id) erros.fundo_id = 'errors.ERR_FUNDO_INVALIDO'
  if (form.categoria.trim().length < 2) erros.categoria = 'errors.ERR_CATEGORIA_INVALIDA'
  if (form.descricao.trim().length < 3) erros.descricao = 'errors.ERR_DESCRICAO_INVALIDA'
  if (!form.competencia) erros.competencia = 'errors.ERR_COMPETENCIA_INVALIDA'
  else if (form.competencia > mesAtual) erros.competencia = 'errors.ERR_COMPETENCIA_FUTURA'
  const arquivoInvalido = validarArquivo(arquivo)
  if (arquivoInvalido) erros.comprovante = arquivoInvalido
  return erros
}

export function paraNovoLancamento(form: FormLancamento): NovoLancamento {
  return {
    tipo: form.tipo,
    fundo_id: form.fundo_id,
    categoria: form.categoria.trim(),
    descricao: form.descricao.trim(),
    valor_centavos: paraCentavos(form.valorTexto) ?? 0,
    competencia: form.competencia,
    ...(form.tipo === 'ENTRADA' && form.membro_id ? { membro_id: form.membro_id } : {}),
  }
}

export async function sha256Hex(arquivo: Blob): Promise<string> {
  const hash = await crypto.subtle.digest('SHA-256', await arquivo.arrayBuffer())
  return Array.from(new Uint8Array(hash), (b) => b.toString(16).padStart(2, '0')).join('')
}

/** Pede a URL, envia o arquivo e devolve o que o lançamento precisa guardar. */
export async function anexarComprovante(
  repo: Pick<FinanceiroRepository, 'urlUpload' | 'enviarArquivo'>,
  arquivo: Blob,
): Promise<{ comprovante_key: string; comprovante_sha256: string }> {
  const { key, url } = await repo.urlUpload(arquivo.type, arquivo.size)
  await repo.enviarArquivo(url, arquivo)
  return { comprovante_key: key, comprovante_sha256: await sha256Hex(arquivo) }
}

/** Mesma chave enquanto o conteúdo for o mesmo: reenvio após falha de rede não duplica. */
export function chavePorConteudo(gerar: () => string) {
  let anterior = ''
  let chave = ''
  return (conteudo: unknown): string => {
    const texto = JSON.stringify(conteudo)
    if (texto !== anterior) {
      anterior = texto
      chave = gerar()
    }
    return chave
  }
}

export interface FormCompromisso {
  missionario_nome: string
  campo_missionario: string
  valorTexto: string
  ativo: boolean
}

export function formCompromisso(c?: Compromisso): FormCompromisso {
  return {
    missionario_nome: c?.missionario_nome ?? '',
    campo_missionario: c?.campo_missionario ?? '',
    valorTexto: centavosParaTexto(c?.valor_mensal_centavos ?? 0),
    ativo: c?.ativo ?? true,
  }
}

export function validarCompromisso(form: FormCompromisso): Record<string, string> {
  const erros: Record<string, string> = {}
  if (form.missionario_nome.trim().length < 3) erros.missionario_nome = 'errors.ERR_MISSIONARIO_INVALIDO'
  if (form.campo_missionario.trim().length < 2) erros.campo_missionario = 'errors.ERR_CAMPO_INVALIDO'
  if (!paraCentavos(form.valorTexto)) erros.valor_mensal_centavos = 'financeiro.form.valorInvalido'
  return erros
}

export function paraCompromisso(form: FormCompromisso): DadosCompromisso {
  return {
    missionario_nome: form.missionario_nome.trim(),
    campo_missionario: form.campo_missionario.trim(),
    valor_mensal_centavos: paraCentavos(form.valorTexto) ?? 0,
    ativo: form.ativo,
  }
}

export const totalAtivo = (compromissos: Compromisso[]) =>
  compromissos.reduce((soma, c) => soma + (c.ativo ? c.valor_mensal_centavos : 0), 0)

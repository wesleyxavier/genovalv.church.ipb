/** Regras de apresentação de membros. O backend continua sendo a autoridade. */
import type { Session } from '@/shared/session/session'
import type {
  Consulta,
  DadosMembro,
  Ficha,
  FichaCompleta,
  MembroBasico,
  Vinculo,
} from '../repository/membros.repository'

export const CONSENTIMENTO_VERSAO = '1.0'
export const TAMANHO_PAGINA = 20
export const VINCULOS: Vinculo[] = ['MEMBRO', 'CONGREGADO', 'VISITANTE']

export interface Filtro {
  q: string
  situacao: 'todos' | 'ativos' | 'inativos'
  vinculo: Vinculo | ''
}

export function montarConsulta(filtro: Filtro, page: number): Consulta {
  return {
    q: filtro.q.trim() || undefined,
    situacao: filtro.situacao === 'todos' ? undefined : filtro.situacao,
    vinculo: filtro.vinculo || undefined,
    page,
    page_size: TAMANHO_PAGINA,
  }
}

export function fichaCompleta(ficha: Ficha): ficha is FichaCompleta {
  return 'consentimento_lgpd_em' in ficha
}

export function formatarCpf(cpf: string | null): string {
  return cpf?.replace(/^(\d{3})(\d{3})(\d{3})(\d{2})$/, '$1.$2.$3-$4') ?? ''
}

export function formatarTelefone(telefone: string | null): string {
  return telefone?.replace(/^(\d{2})(\d{4,5})(\d{4})$/, '($1) $2-$3') ?? ''
}

export interface Acoes {
  editar: boolean
  inativar: boolean
  reativar: boolean
  anonimizar: boolean
  exportar: boolean
}

/** Somente Admin altera um Admin; ninguém inativa nem anonimiza a si mesmo (design D3). */
export function acoesDisponiveis(session: Session, ficha: Ficha): Acoes {
  const proprio = session.usuario?.id === ficha.id
  const anonimizado = fichaCompleta(ficha) && ficha.anonimizado_em !== null
  const gerencia =
    session.pode('MembroEditar') && !anonimizado && (ficha.perfil !== 'Admin' || session.perfil === 'Admin')
  return {
    editar: gerencia,
    inativar: gerencia && ficha.ativo && !proprio,
    reativar: gerencia && !ficha.ativo,
    anonimizar: gerencia && !proprio,
    exportar: proprio || session.escopo('MembroExportarLgpd') === 'Global',
  }
}

export interface Formulario {
  nome_completo: string
  nome_exibicao: string
  cpf: string
  telefone: string
  email: string
  data_batismo: string
  vinculo: Vinculo
  perfil: MembroBasico['perfil']
  consentimento: boolean
}

export function formularioVazio(): Formulario {
  return {
    nome_completo: '',
    nome_exibicao: '',
    cpf: '',
    telefone: '',
    email: '',
    data_batismo: '',
    vinculo: 'MEMBRO',
    perfil: 'Membro',
    consentimento: false,
  }
}

export function formularioDe(ficha: FichaCompleta): Formulario {
  return {
    nome_completo: ficha.nome_completo,
    nome_exibicao: ficha.nome_exibicao,
    cpf: formatarCpf(ficha.cpf),
    telefone: formatarTelefone(ficha.telefone),
    email: ficha.email ?? '',
    data_batismo: ficha.data_batismo ?? '',
    vinculo: ficha.vinculo,
    perfil: ficha.perfil,
    consentimento: true,
  }
}

/** `perfil` só é enviado por Admin; o consentimento, só no cadastro. */
export function dadosDe(form: Formulario, opcoes: { novo: boolean; admin: boolean }): DadosMembro {
  const opcional = (valor: string) => valor.trim() || null
  return {
    nome_completo: form.nome_completo,
    nome_exibicao: form.nome_exibicao,
    cpf: opcional(form.cpf),
    telefone: opcional(form.telefone),
    email: opcional(form.email),
    data_batismo: opcional(form.data_batismo),
    vinculo: form.vinculo,
    ...(opcoes.admin ? { perfil: form.perfil } : {}),
    ...(opcoes.novo
      ? { consentimento_lgpd_versao: form.consentimento ? CONSENTIMENTO_VERSAO : null }
      : {}),
  }
}

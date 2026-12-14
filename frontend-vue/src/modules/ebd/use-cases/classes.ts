import type { Aluno, DadosClasse, Pessoa } from '../repository/ebd.repository'

export interface FormularioClasse {
  nome: string
  faixa_etaria: string
  professor_id: string
  ativa: boolean
}

export const formularioVazio = (): FormularioClasse => ({ nome: '', faixa_etaria: '', professor_id: '', ativa: true })

/** Erros por campo antes de enviar; o servidor continua sendo a autoridade. */
export function validarClasse(form: FormularioClasse): Record<string, string> {
  const erros: Record<string, string> = {}
  const nome = form.nome.trim()
  if (nome.length < 2 || nome.length > 80) erros.nome = 'errors.ERR_CLASSE_NOME_INVALIDO'
  if (!form.professor_id) erros.professor_id = 'errors.ERR_PROFESSOR_INVALIDO'
  return erros
}

export function paraDados(form: FormularioClasse): DadosClasse {
  return {
    nome: form.nome.trim(),
    faixa_etaria: form.faixa_etaria.trim() || null,
    professor_id: form.professor_id,
    ativa: form.ativa,
  }
}

/** Professores da EBD primeiro: são os que conseguem fazer a chamada no próprio celular. */
export function separarProfessores(pessoas: Pessoa[]): { professores: Pessoa[]; outros: Pessoa[] } {
  return {
    professores: pessoas.filter((p) => p.perfil === 'ProfessorEBD'),
    outros: pessoas.filter((p) => p.perfil !== 'ProfessorEBD'),
  }
}

const semAcento = (texto: string) => texto.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()

/** Quem ainda não está na turma e casa com a busca, ignorando acentos. */
export function candidatos(pessoas: Pessoa[], alunos: Aluno[], busca: string, limite = 8): Pessoa[] {
  const termo = semAcento(busca.trim())
  if (termo.length < 2) return []
  const matriculados = new Set(alunos.map((a) => a.membro_id))
  return pessoas
    .filter((p) => !matriculados.has(p.id) && semAcento(p.nome_completo).includes(termo))
    .slice(0, limite)
}

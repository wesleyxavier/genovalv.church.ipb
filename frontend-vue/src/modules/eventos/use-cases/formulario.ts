import type { DadosEvento, Evento } from '../repository/eventos.repository'
import { diaDe, horaDe } from './agenda'

export interface FormularioEvento {
  titulo: string
  data_inicio: string
  hora_inicio: string
  data_fim: string
  hora_fim: string
  local: string
  responsavel: string
  descricao: string
}

export const formularioVazio = (): FormularioEvento => ({
  titulo: '',
  data_inicio: '',
  hora_inicio: '',
  data_fim: '',
  hora_fim: '',
  local: '',
  responsavel: '',
  descricao: '',
})

export function formularioDe(evento: Evento): FormularioEvento {
  return {
    titulo: evento.titulo,
    data_inicio: diaDe(evento.inicio),
    hora_inicio: horaDe(evento.inicio),
    data_fim: diaDe(evento.fim),
    hora_fim: horaDe(evento.fim),
    local: evento.local ?? '',
    responsavel: evento.responsavel ?? '',
    descricao: evento.descricao ?? '',
  }
}

/** Sem data de término, o evento termina no dia em que começa. */
function instantes(form: FormularioEvento) {
  return {
    inicio: `${form.data_inicio}T${form.hora_inicio}`,
    fim: `${form.data_fim || form.data_inicio}T${form.hora_fim}`,
  }
}

export function dadosDe(form: FormularioEvento): DadosEvento {
  return {
    titulo: form.titulo.trim(),
    descricao: form.descricao.trim() || null,
    ...instantes(form),
    local: form.local.trim() || null,
    responsavel: form.responsavel.trim() || null,
  }
}

/** Erros por campo antes de enviar; o servidor repete as mesmas regras. */
export function validar(form: FormularioEvento): Record<string, string> {
  const erros: Record<string, string> = {}
  const invalido = 'errors.ERR_DATA_HORA_INVALIDA'
  if (form.titulo.trim().length < 3) erros.titulo = 'errors.ERR_TITULO_INVALIDO'
  if (!form.data_inicio) erros.data_inicio = invalido
  if (!form.hora_inicio) erros.hora_inicio = invalido
  if (!form.hora_fim) erros.hora_fim = invalido
  const completo = form.data_inicio && form.hora_inicio && form.hora_fim
  const { inicio, fim } = instantes(form)
  if (completo && fim < inicio) erros.hora_fim = 'errors.ERR_FIM_ANTES_DO_INICIO'
  return erros
}

/** A API responde por `inicio` e `fim`; a tela tem data e hora separadas. */
export function camposDaTela(erros: Record<string, string>): Record<string, string> {
  const { inicio, fim, ...outros } = erros
  return { ...outros, ...(inicio && { data_inicio: inicio }), ...(fim && { hora_fim: fim }) }
}

import type { DadosPerfil, MeuPerfil } from '../repository/perfil.repository'

export interface FormularioPerfil {
  nome_completo: string
  telefone: string
  data_nascimento: string
}

/** `telefone` chega já formatado para exibição. */
export function formularioDe(perfil: MeuPerfil, telefone: string): FormularioPerfil {
  return {
    nome_completo: perfil.nome_completo,
    telefone,
    data_nascimento: perfil.data_nascimento ?? '',
  }
}

export function dadosDe(form: FormularioPerfil): DadosPerfil {
  return {
    nome_completo: form.nome_completo,
    telefone: form.telefone.trim() || null,
    data_nascimento: form.data_nascimento || null,
  }
}

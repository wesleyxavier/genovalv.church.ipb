import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import type { Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Aluno, ClasseDetalhe, EbdRepository, Pessoa, ResumoChamada } from '../repository/ebd.repository'
import { candidatos } from '../use-cases/classes'

export interface ClasseContexto {
  repo: EbdRepository
  session: Session
  tr: Tradutor
  classeId: string
}

/** Turma: alunos, matrículas e chamadas anteriores. */
export function useClasseViewModel({ repo, session, tr, classeId }: ClasseContexto) {
  const classe = shallowRef<ClasseDetalhe | null>(null)
  const historico = shallowRef<ResumoChamada[]>([])
  const pessoas = shallowRef<Pessoa[]>([])
  const busca = ref('')
  const carregando = ref(true)
  const ocupado = ref(false)
  const erro = ref<Mensagem | null>(null)
  /** Aluno aguardando confirmação de remoção. */
  const removendo = shallowRef<Aluno | null>(null)

  const gerencia = computed(() => session.pode('EbdGerenciar'))
  const registra = computed(() => session.pode('EbdRegistrarChamada'))
  const sugestoes = computed(() => candidatos(pessoas.value, classe.value?.alunos ?? [], busca.value))

  function falha(e: unknown) {
    erro.value = mensagemDeErro(e, tr.te)
    announce(tr.t(erro.value.key, erro.value.params), 'assertive')
  }

  async function carregar() {
    erro.value = null
    try {
      const [turma, chamadas] = await Promise.all([repo.obterClasse(classeId), repo.historico(classeId)])
      classe.value = turma
      historico.value = chamadas
      if (gerencia.value && !pessoas.value.length) pessoas.value = await repo.pessoas()
    } catch (e) {
      falha(e)
    }
    carregando.value = false
  }

  async function alterar(mutacao: () => Promise<void>, mensagem: string) {
    if (ocupado.value) return
    ocupado.value = true
    erro.value = null
    try {
      await mutacao()
      classe.value = await repo.obterClasse(classeId)
      announce(mensagem)
    } catch (e) {
      falha(e)
    }
    ocupado.value = false
  }

  async function matricular(pessoa: Pessoa) {
    await alterar(
      () => repo.matricular(classeId, pessoa.id),
      tr.t('ebd.classe.matriculado', { nome: pessoa.nome_completo }),
    )
    busca.value = ''
  }

  async function confirmarRemocao() {
    const aluno = removendo.value
    if (!aluno) return
    await alterar(
      () => repo.desmatricular(classeId, aluno.membro_id),
      tr.t('ebd.classe.removido', { nome: aluno.nome }),
    )
    removendo.value = null
  }

  return {
    classe,
    historico,
    busca,
    sugestoes,
    carregando,
    ocupado,
    erro,
    removendo,
    gerencia,
    registra,
    carregar,
    matricular,
    confirmarRemocao,
  }
}

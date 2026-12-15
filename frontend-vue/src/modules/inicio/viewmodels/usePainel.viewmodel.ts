import { computed, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { type Mensagem, mensagemDeErro } from '@/shared/helpers/errors'
import { filtrarMenu } from '@/shared/helpers/registry'
import type { Session } from '@/shared/session/session'
import type { MenuItem } from '@/shared/types/module'
import type { Tradutor } from '@/shared/types/tradutor'
import type { Aniversariantes, PainelAdministrativo, PainelMembro, PainelRepository } from '../repository/painel.repository'

export interface PainelContexto {
  session: Session
  menu: MenuItem[]
  repo: PainelRepository
  tr: Tradutor
}

/** Itens de aniversariantes mostrados no painel administrativo. */
const PREVIA = 3

export function usePainelViewModel({ session, menu, repo, tr }: PainelContexto) {
  const nome = computed(() => session.usuario?.nome_exibicao ?? '')
  const perfil = computed(() => session.perfil)
  const administrativo = computed(() => session.pode('PainelAdministrativo'))
  const veAniversariantes = computed(() => session.pode('AniversarianteVer'))
  const atalhos = computed(() =>
    filtrarMenu(
      menu,
      (acao) => session.pode(acao),
      (acao) => session.escopo(acao),
    ).filter((item) => item.to !== '/'),
  )

  const membro = shallowRef<PainelMembro | null>(null)
  const gestao = shallowRef<PainelAdministrativo | null>(null)
  const aniversariantes = shallowRef<Aniversariantes | null>(null)
  const carregando = ref(true)
  const erro = shallowRef<Mensagem | null>(null)

  async function carregar() {
    carregando.value = true
    erro.value = null
    try {
      if (administrativo.value) {
        gestao.value = await repo.administrativo()
        if (veAniversariantes.value) {
          const mes = await repo.aniversariantes()
          aniversariantes.value = { ...mes, items: mes.items.slice(0, PREVIA) }
        }
      } else {
        membro.value = await repo.membro()
      }
    } catch (e) {
      erro.value = mensagemDeErro(e, tr.te)
      announce(tr.t(erro.value.key, erro.value.params), 'assertive')
    }
    carregando.value = false
  }

  return { nome, perfil, administrativo, atalhos, membro, gestao, aniversariantes, carregando, erro, carregar }
}

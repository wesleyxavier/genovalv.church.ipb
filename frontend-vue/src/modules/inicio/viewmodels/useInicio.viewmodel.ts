import { computed, ref } from 'vue'
import { formatarDataHora } from '@/shared/helpers/format'
import { filtrarMenu } from '@/shared/helpers/registry'
import type { Session } from '@/shared/session/session'
import type { MenuItem } from '@/shared/types/module'
import type { SaudeRepository } from '../repository/saude.repository'
import { type EstadoSistema, verificarSistema } from '../use-cases/verificar-sistema'

export interface InicioContexto {
  session: Session
  menu: MenuItem[]
  saude: SaudeRepository
}

export function useInicioViewModel({ session, menu, saude }: InicioContexto) {
  const nome = computed(() => session.usuario?.nome_exibicao ?? '')
  const perfil = computed(() => session.perfil)
  const atalhos = computed(() =>
    filtrarMenu(
      menu,
      (acao) => session.pode(acao),
      (acao) => session.escopo(acao),
    ).filter((item) => item.to !== '/'),
  )
  const sessaoAte = computed(() => formatarDataHora(session.expiresAt))
  const aparelhoAte = computed(() => formatarDataHora(session.deviceExpiresAt))
  const sistema = ref<EstadoSistema>('verificando')

  async function verificar() {
    sistema.value = 'verificando'
    sistema.value = await verificarSistema(saude)
  }

  return { nome, perfil, atalhos, sessaoAte, aparelhoAte, sistema, verificar }
}

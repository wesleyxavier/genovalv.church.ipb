import { reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Perfil, Session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import type { AdministracaoRepository, Usuario } from '../repository/administracao.repository'
import { TAMANHO_PAGINA } from '../use-cases/administracao'

export interface UsuariosContexto {
  repo: AdministracaoRepository
  session: Session
  tr: Tradutor
}

export function useUsuariosViewModel({ repo, session, tr }: UsuariosContexto) {
  const filtro = reactive({ q: '', perfil: '' })
  const itens = shallowRef<Usuario[]>([])
  const total = ref(0)
  const pagina = ref(1)
  const carregando = ref(true)
  const lista = useAcao(tr)
  const acao = useAcao(tr)

  const selecionado = shallowRef<Usuario | null>(null)
  const perfilEscolhido = ref<Perfil>('Membro')
  const convite = shallowRef<{ link_simulado?: string } | null>(null)
  const proprio = (id: string) => id === session.usuario?.id

  async function carregar(numero = pagina.value) {
    pagina.value = numero
    carregando.value = true
    const ok = await lista.executar(async () => {
      const resposta = await repo.usuarios({ q: filtro.q.trim(), perfil: filtro.perfil, page: numero })
      itens.value = resposta.items
      total.value = resposta.total
      announce(tr.t('administracao.usuarios.resultados', { total: resposta.total }))
    })
    if (!ok) {
      itens.value = []
      total.value = 0
    }
    carregando.value = false
  }

  /** Mudança de filtro volta à primeira página. */
  const buscar = () => carregar(1)

  function abrir(usuario: Usuario) {
    selecionado.value = usuario
    perfilEscolhido.value = usuario.perfil
    convite.value = null
    acao.erro.value = null
  }

  function fechar() {
    selecionado.value = null
  }

  /** Conclui a ação, fecha o diálogo e atualiza a lista. */
  async function aplicar(pedido: (id: string) => Promise<unknown>, mensagem: string) {
    const usuario = selecionado.value
    if (!usuario) return
    const ok = await acao.executar(() => pedido(usuario.id))
    if (!ok) return
    fechar()
    await carregar()
    announce(tr.t(mensagem))
  }

  const salvarPerfil = () =>
    aplicar((id) => repo.mudarPerfil(id, perfilEscolhido.value), 'administracao.usuarios.perfilSalvo')
  const bloquear = () => aplicar((id) => repo.bloquear(id), 'administracao.usuarios.bloqueadoOk')
  const desbloquear = () => aplicar((id) => repo.desbloquear(id), 'administracao.usuarios.desbloqueadoOk')
  const revogar = () => aplicar((id) => repo.revogar(id), 'administracao.usuarios.revogadoOk')

  /** O diálogo continua aberto para mostrar o link em desenvolvimento. */
  async function convidar() {
    const usuario = selecionado.value
    if (!usuario) return
    convite.value = null
    const ok = await acao.executar(async () => {
      convite.value = await repo.convidar(usuario.id)
      announce(tr.t('administracao.usuarios.conviteCriado'))
    })
    if (ok) await carregar()
  }

  return {
    filtro,
    itens,
    total,
    pagina,
    tamanho: TAMANHO_PAGINA,
    carregando,
    erro: lista.erro,
    selecionado,
    perfilEscolhido,
    convite,
    erroDaAcao: acao.erro,
    ocupado: acao.ocupado,
    proprio,
    carregar,
    buscar,
    abrir,
    fechar,
    salvarPerfil,
    bloquear,
    desbloquear,
    revogar,
    convidar,
  }
}

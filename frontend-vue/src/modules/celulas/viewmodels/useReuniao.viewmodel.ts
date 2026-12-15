import { computed, reactive, ref, shallowRef } from 'vue'
import { announce } from '@/shared/composables/useAnnouncer'
import { centavosParaTexto, dataDeHoje, paraCentavos } from '@/shared/helpers/format'
import { useAcao } from '@/shared/helpers/useAcao'
import type { Tradutor } from '@/shared/types/tradutor'
import type { CelulaDetalhe, CelulasRepository, Reuniao } from '../repository/celulas.repository'
import { reuniaoNaData, reuniaoVazia, ultimoEncontro } from '../use-cases/celulas'

export interface ReuniaoContexto {
  repo: Pick<CelulasRepository, 'obter' | 'reunioes' | 'registrar' | 'corrigir'>
  tr: Tradutor
  celulaId: string
  /** Data pedida (correção a partir do histórico); ausente usa o último encontro. */
  dataInicial?: string
  agora: () => Date
  aoConcluir: () => unknown
}

/** Registro da reunião semanal; a mesma data abre a reunião existente para correção. */
export function useReuniaoViewModel({ repo, tr, celulaId, dataInicial, agora, aoConcluir }: ReuniaoContexto) {
  const hoje = dataDeHoje(agora())
  const celula = shallowRef<CelulaDetalhe | null>(null)
  const reunioes = shallowRef<Reuniao[]>([])
  const form = reactive(reuniaoVazia(hoje))
  const reuniaoId = ref<string | null>(null)
  const ofertaTexto = ref('')
  const carregando = ref(true)
  const { erro, erros, ocupado, executar, invalido } = useAcao(tr)

  const corrigindo = computed(() => reuniaoId.value !== null)
  const ofertaInvalida = computed(() => paraCentavos(ofertaTexto.value) === null)

  function mudarData(data: string) {
    const { id, dados } = reuniaoNaData(reunioes.value, data)
    reuniaoId.value = id
    Object.assign(form, dados)
    ofertaTexto.value = centavosParaTexto(dados.oferta_centavos)
    if (id) announce(tr.t('celulas.reuniao.jaRegistrada'))
  }

  async function carregar() {
    await executar(async () => {
      const [detalhe, historico] = await Promise.all([repo.obter(celulaId), repo.reunioes(celulaId)])
      celula.value = detalhe
      reunioes.value = historico
      mudarData(dataInicial ?? ultimoEncontro(detalhe.dia_semana, hoje))
    })
    carregando.value = false
  }

  async function salvar() {
    const centavos = paraCentavos(ofertaTexto.value)
    const faltando: Record<string, string> = {}
    if (!form.data_reuniao) faltando.data_reuniao = 'errors.ERR_DATA_REUNIAO_INVALIDA'
    else if (form.data_reuniao > hoje) faltando.data_reuniao = 'errors.ERR_DATA_REUNIAO_FUTURA'
    if (centavos === null) faltando.oferta_centavos = 'celulas.reuniao.ofertaInvalida'
    if (invalido(faltando)) return false

    const dados = { ...form, oferta_centavos: centavos!, pedidos_oracao: form.pedidos_oracao?.trim() || null }
    const salvo = await executar(async () => {
      if (reuniaoId.value) await repo.corrigir(celulaId, reuniaoId.value, dados)
      else await repo.registrar(celulaId, dados)
      announce(tr.t('celulas.reuniao.salva'))
      await aoConcluir()
    })
    // Outra pessoa registrou antes: mostra o que está gravado para conferir e corrigir.
    if (!salvo && erro.value?.key === 'errors.ERR_REUNIAO_DUPLICADA') {
      const mensagem = erro.value
      await executar(async () => {
        reunioes.value = await repo.reunioes(celulaId)
        mudarData(form.data_reuniao)
      })
      erro.value ??= mensagem
    }
    return salvo
  }

  return {
    hoje,
    celula,
    form,
    ofertaTexto,
    ofertaInvalida,
    corrigindo,
    carregando,
    salvando: ocupado,
    erro,
    erros,
    carregar,
    mudarData,
    salvar,
  }
}

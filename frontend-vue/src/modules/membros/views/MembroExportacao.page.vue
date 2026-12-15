<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import DataTable from '@/shared/components/organisms/DataTable.vue'
import { formatarCentavos, formatarData, formatarDataHora } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import ErroMensagem from '../components/ErroMensagem.vue'
import LinkBotao from '../components/LinkBotao.vue'
import ListaDados from '../components/ListaDados.vue'
import { createMembrosRepository } from '../repository/membros.repository'
import { formatarCpf, formatarTelefone } from '../use-cases/membros'
import { useExportacaoViewModel } from '../viewmodels/useExportacao.viewmodel'

const { t, te } = useI18n()
const id = String(useRoute().params.id)
const { dados, carregando, erro, carregar, imprimir } = useExportacaoViewModel({
  repo: createMembrosRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
  id,
  imprimir: () => window.print(),
})
onMounted(carregar)

const cadastro = computed(() => {
  const m = dados.value!.cadastro
  const ou = (valor: string) => valor || t('membros.campos.naoInformado')
  const vinculos = dados.value!.vinculos
  const nenhum = t('membros.ficha.semVinculo')
  return [
    { rotulo: t('membros.campos.nomeCompleto'), valor: m.nome_completo },
    { rotulo: t('membros.campos.nomeExibicao'), valor: m.nome_exibicao },
    { rotulo: t('membros.campos.cpf'), valor: ou(formatarCpf(m.cpf)) },
    { rotulo: t('membros.campos.telefone'), valor: ou(formatarTelefone(m.telefone)) },
    { rotulo: t('membros.campos.email'), valor: ou(m.email ?? '') },
    { rotulo: t('membros.campos.dataNascimento'), valor: ou(formatarData(m.data_nascimento ?? '')) },
    { rotulo: t('membros.campos.familia'), valor: ou(m.familia ?? '') },
    { rotulo: t('membros.campos.dataBatismo'), valor: ou(formatarData(m.data_batismo ?? '')) },
    { rotulo: t('membros.campos.vinculo'), valor: t(`membros.vinculos.${m.vinculo}`) },
    { rotulo: t('membros.campos.perfil'), valor: t(`common.perfis.${m.perfil}`) },
    {
      rotulo: t('membros.ficha.consentimento'),
      valor: t('membros.ficha.consentimentoValor', {
        versao: m.consentimento_lgpd_versao,
        data: formatarDataHora(m.consentimento_lgpd_em),
      }),
    },
    { rotulo: t('membros.ficha.turmas'), valor: vinculos.turmas.join(', ') || nenhum },
    { rotulo: t('membros.ficha.celulas'), valor: vinculos.celulas.join(', ') || nenhum },
    { rotulo: t('membros.ficha.ministerios'), valor: vinculos.ministerios.join(', ') || nenhum },
  ]
})

const coluna = (key: string, align?: 'right') => ({ key, label: t(`membros.exportacao.${key}`), align })
const colunasPresencas = computed(() => ['data', 'classe', 'presenca'].map((key) => coluna(key)))
const colunasContribuicoes = computed(() => [
  ...['data', 'competencia', 'fundo', 'categoria', 'tipo'].map((key) => coluna(key)),
  coluna('valor', 'right'),
])
const presencas = computed(() =>
  dados.value!.presencas.map((p, i) => ({
    ordem: i,
    data: formatarData(p.data_aula),
    classe: p.classe,
    presenca: t(p.presente ? 'membros.exportacao.presente' : 'membros.exportacao.ausente'),
  })),
)
const contribuicoes = computed(() =>
  dados.value!.contribuicoes.map((c, i) => ({
    ordem: i,
    data: formatarDataHora(c.data),
    competencia: c.competencia,
    fundo: c.fundo,
    categoria: c.categoria,
    tipo: c.estornado ? `${c.tipo} (${t('membros.exportacao.estornado')})` : c.tipo,
    valor: formatarCentavos(c.valor_centavos),
  })),
)
</script>

<template>
  <PageHeader :title="t('membros.exportacao.title')">
    <div class="no-print flex flex-wrap gap-3">
      <LinkBotao :to="`/membros/${id}`" variant="secondary">{{ t('membros.exportacao.voltar') }}</LinkBotao>
      <AppButton v-if="dados" @click="imprimir">{{ t('membros.exportacao.imprimir') }}</AppButton>
    </div>
  </PageHeader>
  <ErroMensagem :erro="erro" />
  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

  <template v-if="dados">
    <p class="mb-4 text-sm text-muted">{{ t('membros.exportacao.geradoEm', { data: formatarDataHora(dados.gerado_em) }) }}</p>
    <div class="flex flex-col gap-4">
      <Card :title="t('membros.exportacao.cadastro')"><ListaDados :itens="cadastro" /></Card>
      <Card :title="t('membros.exportacao.presencas')">
        <DataTable
          :columns="colunasPresencas"
          :rows="presencas"
          row-key="ordem"
          :caption="t('membros.exportacao.presencas')"
          :empty-title="t('membros.exportacao.semPresencas')"
        />
      </Card>
      <Card :title="t('membros.exportacao.contribuicoes')">
        <DataTable
          :columns="colunasContribuicoes"
          :rows="contribuicoes"
          row-key="ordem"
          :caption="t('membros.exportacao.contribuicoes')"
          :empty-title="t('membros.exportacao.semContribuicoes')"
        />
      </Card>
    </div>
  </template>
</template>

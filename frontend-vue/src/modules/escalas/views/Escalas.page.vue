<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { formatarDataHora, formatarDiaData } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import { offlineDeps, tradutor } from '../deps'
import { useEscalasViewModel } from '../viewmodels/useEscalas.viewmodel'

const { t } = useI18n()
const vm = useEscalasViewModel({ deps: offlineDeps, session, tr: tradutor })
const { grupos, periodo, sincronizadoEm, semPacote, carregando, erro, podeCriar, podeEscalar, podeVincular } = vm
const online = useOnline()
onMounted(vm.carregar)

const PERIODOS = ['proximos', 'anteriores'] as const
const link = 'inline-flex min-h-11 items-center justify-center gap-2 rounded-lg border px-4 text-sm font-semibold'
const primario = `${link} border-brand bg-brand text-on-brand`
const secundario = `${link} border-line-strong bg-surface text-ink`
</script>

<template>
  <header class="mb-4 flex flex-wrap items-start justify-between gap-3">
    <div>
      <h1 class="text-2xl font-extrabold sm:text-3xl">{{ t('escalas.title') }}</h1>
      <p class="text-muted">{{ t('escalas.descricao') }}</p>
    </div>
    <div class="flex flex-wrap gap-2">
      <RouterLink v-if="podeCriar" to="/escalas/novo" :class="primario">{{ t('escalas.novoCulto') }}</RouterLink>
      <RouterLink v-if="grupos.length" to="/escalas/imprimir" :class="secundario">{{ t('escalas.imprimir') }}</RouterLink>
      <RouterLink v-if="podeVincular" to="/escalas/ministerios" :class="secundario">{{ t('escalas.equipes') }}</RouterLink>
    </div>
  </header>

  <div class="mb-4 flex gap-2" role="group" :aria-label="t('escalas.periodo')">
    <AppButton
      v-for="opcao in PERIODOS"
      :key="opcao"
      :variant="periodo === opcao ? 'primary' : 'secondary'"
      :aria-pressed="periodo === opcao"
      @click="vm.mostrar(opcao)"
    >
      {{ t(`escalas.${opcao}`) }}
    </AppButton>
  </div>

  <p v-if="sincronizadoEm" class="mb-4 flex items-start gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink" data-testid="do-aparelho">
    <AppIcon name="offline" /> {{ t('escalas.doAparelho', { quando: formatarDataHora(sincronizadoEm) }) }}
  </p>
  <p v-if="erro" class="mb-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>

  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else-if="semPacote">
    <EmptyState icon="offline" :title="t('escalas.semPacote')">
      <AppButton v-if="online" @click="vm.carregar">{{ t('common.tentarNovamente') }}</AppButton>
    </EmptyState>
  </Card>
  <Card v-else-if="!grupos.length && !erro">
    <EmptyState icon="calendar" :title="t(periodo === 'proximos' ? 'escalas.vazio' : 'escalas.vazioAnteriores')" />
  </Card>

  <ul v-else class="grid gap-4 lg:grid-cols-2">
    <li v-for="culto in grupos" :key="culto.id" class="flex flex-col gap-3 rounded-xl border border-line bg-surface p-4 shadow-sm">
      <div>
        <h2 class="text-lg font-extrabold">{{ culto.titulo }}</h2>
        <p class="flex items-center gap-2 text-sm font-semibold text-muted">
          <AppIcon name="calendar" :size="18" />
          {{ formatarDiaData(culto.data_culto) }} · {{ t('escalas.horario', { inicio: culto.horario_inicio, fim: culto.horario_fim }) }}
        </p>
      </div>
      <p v-if="!culto.ministerios.length" class="text-sm text-muted">{{ t('escalas.semEscala') }}</p>
      <section v-for="grupo in culto.ministerios" :key="grupo.ministerio">
        <h3 class="border-b border-line pb-1 text-sm font-bold text-accent-strong">{{ grupo.ministerio }}</h3>
        <ul>
          <li v-for="item in grupo.itens" :key="item.id" class="flex items-center justify-between gap-2 py-1.5">
            <p class="min-w-0 text-sm"><span class="font-semibold">{{ item.nome }}</span> · {{ item.funcao }}</p>
            <StatusTag :tone="item.confirmado ? 'success' : 'warning'" :icon="item.confirmado ? 'check' : 'clock'">
              {{ t(item.confirmado ? 'escalas.confirmado' : 'escalas.aConfirmar') }}
            </StatusTag>
          </li>
        </ul>
      </section>
      <div v-if="podeEscalar || podeCriar" class="mt-auto flex flex-wrap gap-2 pt-1">
        <RouterLink
          v-if="podeEscalar"
          :to="`/escalas/${culto.id}`"
          :class="secundario"
          :aria-label="t('escalas.montarDe', { culto: culto.titulo, data: formatarDiaData(culto.data_culto) })"
        >
          {{ t('escalas.montarCurto') }}
        </RouterLink>
        <RouterLink
          v-if="podeCriar"
          :to="`/escalas/${culto.id}/editar`"
          :class="`${link} border-transparent text-accent-strong`"
          :aria-label="t('escalas.editarDe', { culto: culto.titulo, data: formatarDiaData(culto.data_culto) })"
        >
          {{ t('escalas.editarCurto') }}
        </RouterLink>
      </div>
    </li>
  </ul>
</template>

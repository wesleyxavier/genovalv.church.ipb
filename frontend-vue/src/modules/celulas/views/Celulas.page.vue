<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import { session } from '@/shared/session/session'
import { celulasRepo, tradutor } from '../deps'
import { useCelulasViewModel } from '../viewmodels/useCelulas.viewmodel'

const { t } = useI18n()
const vm = useCelulasViewModel({ repo: celulasRepo, session, tr: tradutor })
const { visiveis, temInativas, mostrarInativas, carregando, erro, gerencia, registra } = vm
onMounted(vm.carregar)

const botao = 'inline-flex min-h-11 items-center justify-center gap-2 rounded-lg border px-4 text-sm font-semibold'
const primario = `${botao} border-brand bg-brand text-on-brand`
</script>

<template>
  <header class="mb-4 flex flex-wrap items-start justify-between gap-3">
    <div>
      <h1 class="text-2xl font-extrabold sm:text-3xl">{{ t('celulas.title') }}</h1>
      <p class="text-muted">{{ t('celulas.descricao') }}</p>
    </div>
    <RouterLink v-if="gerencia" to="/celulas/nova" :class="primario">{{ t('celulas.nova') }}</RouterLink>
  </header>

  <p v-if="erro" class="mb-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <label v-if="gerencia && temInativas" class="mb-4 flex min-h-11 items-center gap-3 text-sm font-semibold">
    <input v-model="mostrarInativas" type="checkbox" class="size-6 accent-brand" />
    {{ t('celulas.mostrarInativas') }}
  </label>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else-if="!visiveis.length && !erro">
    <EmptyState icon="group" :title="t(gerencia ? 'celulas.vazio' : 'celulas.vazioLider')" />
  </Card>

  <ul v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
    <li v-for="celula in visiveis" :key="celula.id" class="flex flex-col gap-3 rounded-xl border border-line bg-surface p-4 shadow-sm">
      <div class="flex items-start gap-3">
        <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent-strong">
          <AppIcon name="group" />
        </span>
        <div class="min-w-0">
          <h2 class="text-lg font-extrabold">{{ celula.nome }}</h2>
          <p class="text-sm font-semibold">
            {{ t('celulas.quando', { dia: t(`celulas.dias.${celula.dia_semana}`), horario: celula.horario, anfitriao: celula.anfitriao_nome }) }}
          </p>
          <p class="text-sm text-muted">{{ t('celulas.lider', { nome: celula.lider_nome }) }}</p>
          <p class="text-sm text-muted">{{ t('celulas.membros', celula.total_membros) }}</p>
        </div>
      </div>
      <StatusTag v-if="!celula.ativa" class="self-start" tone="neutral">{{ t('celulas.inativa') }}</StatusTag>
      <div class="mt-auto flex flex-wrap gap-2">
        <RouterLink
          v-if="registra && celula.ativa"
          :to="`/celulas/${celula.id}/reuniao`"
          :class="[primario, 'flex-1']"
          :aria-label="t('celulas.registrarDe', { nome: celula.nome })"
        >
          {{ t('celulas.registrar') }}
        </RouterLink>
        <RouterLink
          :to="`/celulas/${celula.id}`"
          :class="[botao, 'border-line-strong bg-surface']"
          :aria-label="t('celulas.abrirDe', { nome: celula.nome })"
        >
          {{ t('celulas.abrir') }}
        </RouterLink>
      </div>
    </li>
  </ul>
</template>

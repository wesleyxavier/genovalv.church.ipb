<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { session } from '@/shared/session/session'
import PainelPendencias from '../components/PainelPendencias.vue'
import { ebdDeps, tradutor } from '../deps'
import { useClassesViewModel } from '../viewmodels/useClasses.viewmodel'

const { t } = useI18n()
const { classes, origem, carregando, semPacote, erro, mostrarInativas, inativas, gerencia, registra, carregar } =
  useClassesViewModel({ deps: ebdDeps, session, tr: tradutor })
onMounted(carregar)

const tons = ['bg-accent-soft text-accent-strong', 'bg-gold-soft text-gold-ink', 'bg-cream text-ink']
</script>

<template>
  <PageHeader :title="t('ebd.title')">
    <RouterLink
      v-if="gerencia"
      to="/ebd/nova"
      class="inline-flex min-h-11 items-center gap-2 rounded-lg bg-brand px-4 text-sm font-semibold text-on-brand"
    >
      <span aria-hidden="true">+</span> {{ t('ebd.classes.nova') }}
    </RouterLink>
  </PageHeader>

  <PainelPendencias />

  <p v-if="origem === 'aparelho'" class="mb-4 flex items-center gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink">
    <AppIcon name="offline" /> {{ t('ebd.doAparelho') }}
  </p>
  <p v-if="erro" class="mb-4 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">{{ t(erro.key, erro.params) }}</p>

  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else-if="semPacote">
    <EmptyState icon="offline" :title="t('ebd.classes.semPacote')" />
  </Card>
  <Card v-else-if="!classes.length && !erro">
    <EmptyState icon="book" :title="t('ebd.classes.vazio')" />
  </Card>
  <ul v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
    <li v-for="(classe, i) in classes" :key="classe.id" class="flex flex-col items-center rounded-xl border border-line bg-surface p-4 text-center shadow-sm">
      <span class="flex size-14 items-center justify-center rounded-full" :class="tons[i % tons.length]">
        <AppIcon name="users" :size="28" />
      </span>
      <h2 class="mt-2 text-lg font-extrabold">{{ classe.nome }}</h2>
      <p v-if="classe.faixa_etaria" class="text-sm text-muted">{{ classe.faixa_etaria }}</p>
      <p class="mt-2 text-sm">{{ t('ebd.classes.professor', { nome: classe.professor_nome }) }}</p>
      <p class="text-sm font-bold">{{ t('ebd.classes.alunos', classe.total_alunos) }}</p>
      <StatusTag v-if="!classe.ativa" class="mt-2">{{ t('ebd.classes.inativa') }}</StatusTag>
      <div class="mt-4 flex w-full flex-col gap-2">
        <RouterLink
          v-if="registra && classe.ativa"
          :to="`/ebd/${classe.id}/chamada`"
          :aria-label="t('ebd.classes.fazerChamadaDe', { classe: classe.nome })"
          class="inline-flex min-h-14 items-center justify-center gap-2 rounded-lg bg-brand px-4 text-base font-bold text-on-brand"
        >
          <AppIcon name="check" /> {{ t('ebd.classes.fazerChamada') }}
        </RouterLink>
        <RouterLink
          v-if="origem === 'servidor'"
          :to="`/ebd/${classe.id}`"
          :aria-label="t('ebd.classes.abrirDe', { classe: classe.nome })"
          class="inline-flex min-h-11 items-center justify-center rounded-lg border border-line-strong px-4 text-sm font-semibold"
        >
          {{ t('ebd.classes.abrir') }}
        </RouterLink>
      </div>
    </li>
  </ul>

  <label v-if="inativas" class="mt-4 flex min-h-11 items-center gap-3 text-sm font-semibold">
    <input v-model="mostrarInativas" type="checkbox" class="size-5" />
    {{ t('ebd.classes.mostrarInativas', { total: inativas }) }}
  </label>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import type { IconName } from '@/shared/components/atoms/icons'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'

/** Página provisória dos módulos das próximas fases. */
defineProps<{ icon: IconName }>()
const { t } = useI18n()
const route = useRoute()
</script>

<template>
  <PageHeader :title="t(route.meta.titleKey)" />
  <Card>
    <EmptyState :icon="icon" :title="t('common.emBreveTitulo')" :description="t('common.emBreveDescricao')">
      <RouterLink to="/" class="inline-flex min-h-11 items-center rounded-lg px-4 font-semibold text-accent-strong underline">
        {{ t('common.voltarInicio') }}
      </RouterLink>
    </EmptyState>
  </Card>
</template>

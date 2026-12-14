<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'

const { t } = useI18n()
</script>

<template>
  <PageHeader :title="t('acesso.negado.title')" />
  <Card>
    <EmptyState icon="lock" :title="t('acesso.negado.heading')" :description="t('acesso.negado.descricao')">
      <RouterLink to="/" class="inline-flex min-h-11 items-center rounded-lg bg-brand px-4 font-semibold text-on-brand">
        {{ t('common.voltarInicio') }}
      </RouterLink>
    </EmptyState>
  </Card>
</template>

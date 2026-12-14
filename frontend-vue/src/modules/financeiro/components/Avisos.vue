<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { Mensagem } from '@/shared/helpers/errors'

/** Erro da última ação e bloqueio por falta de rede (spec: nada vai para a Outbox). */
defineProps<{ erro: Mensagem | null; online: boolean }>()
const { t } = useI18n()
</script>

<template>
  <p v-if="!online" class="mb-3 flex items-start gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink" data-testid="financeiro-offline">
    <AppIcon name="offline" /> {{ t('financeiro.offline') }}
  </p>
  <p v-if="erro" class="mb-3 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
</template>

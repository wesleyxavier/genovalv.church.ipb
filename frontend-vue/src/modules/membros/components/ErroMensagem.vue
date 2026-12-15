<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { Mensagem } from '@/shared/helpers/errors'

/** O anúncio para leitor de tela é feito pelo ViewModel. */
defineProps<{ erro: Mensagem | null }>()
const { t } = useI18n()
</script>

<template>
  <p v-if="erro" class="mb-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" />
    {{ t(erro.key, erro.params) }}
  </p>
</template>

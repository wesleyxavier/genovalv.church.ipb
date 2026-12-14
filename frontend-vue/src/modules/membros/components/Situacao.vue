<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import type { Vinculo } from '../repository/membros.repository'

/** Vínculo do membro ativo ou "Inativo", sempre com ícone e texto. */
defineProps<{ vinculo: Vinculo; ativo: boolean }>()
const { t } = useI18n()
</script>

<template>
  <StatusTag v-if="ativo" tone="success">{{ t(`membros.vinculos.${vinculo}`) }}</StatusTag>
  <StatusTag v-else tone="warning">{{ t('membros.inativo') }}</StatusTag>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'

const props = defineProps<{ page: number; pageSize: number; total: number }>()
const emit = defineEmits<{ 'update:page': [number] }>()
const { t } = useI18n()
const paginas = computed(() => Math.max(1, Math.ceil(props.total / props.pageSize)))
</script>

<template>
  <nav :aria-label="t('common.paginacao')" class="mt-3 flex flex-wrap items-center justify-end gap-3">
    <p class="text-sm text-muted">{{ t('common.paginaDe', { page, paginas, total }) }}</p>
    <AppButton variant="secondary" :disabled="page <= 1" @click="emit('update:page', page - 1)">
      {{ t('common.anterior') }}
    </AppButton>
    <AppButton variant="secondary" :disabled="page >= paginas" @click="emit('update:page', page + 1)">
      {{ t('common.proxima') }}
    </AppButton>
  </nav>
</template>

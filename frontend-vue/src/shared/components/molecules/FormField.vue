<script setup lang="ts">
import { computed, useId } from 'vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'

/**
 * Envolve todo `input`, `select` e `textarea` (PRD §3):
 * `<FormField v-slot="attrs" label="Nome" :error="erro"><input v-bind="attrs" v-model="nome" /></FormField>`
 */
const props = defineProps<{ label: string; error?: string; hint?: string; required?: boolean; id?: string }>()

const gerado = useId()
const id = computed(() => props.id ?? gerado)
const describedBy = computed(
  () => [props.hint && `${id.value}-hint`, props.error && `${id.value}-erro`].filter(Boolean).join(' ') || undefined,
)
const attrs = computed(() => ({
  id: id.value,
  class:
    'min-h-11 w-full rounded-lg border border-line-strong bg-surface px-3 py-2 text-ink aria-[invalid=true]:border-danger aria-[invalid=true]:border-2',
  'aria-required': props.required || undefined,
  'aria-invalid': props.error ? true : undefined,
  'aria-describedby': describedBy.value,
}))
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <label :for="id" class="text-sm font-semibold text-ink">
      {{ label }}
      <span v-if="required" aria-hidden="true" class="text-danger">*</span>
    </label>
    <slot v-bind="attrs" />
    <p v-if="hint" :id="`${id}-hint`" class="text-sm text-muted">{{ hint }}</p>
    <p v-if="error" :id="`${id}-erro`" class="flex items-center gap-1.5 text-sm font-medium text-danger">
      <AppIcon name="alert" :size="16" />
      {{ error }}
    </p>
  </div>
</template>

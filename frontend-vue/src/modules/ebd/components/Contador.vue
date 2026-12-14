<script setup lang="ts">
import { useId } from 'vue'
import { useI18n } from 'vue-i18n'

/** Quantidade com botões grandes; também aceita digitação. */
defineProps<{ label: string; valor: number }>()
const emit = defineEmits<{ alterar: [valor: number] }>()
const { t } = useI18n()
const id = useId()
</script>

<template>
  <div class="flex items-center justify-between gap-3">
    <label :for="id" class="font-semibold">{{ label }}</label>
    <div class="flex items-center gap-2">
      <button
        type="button"
        class="flex size-12 items-center justify-center rounded-lg border border-line-strong bg-surface text-2xl font-bold disabled:opacity-40"
        :disabled="valor <= 0"
        :aria-label="t('ebd.chamada.diminuir', { campo: label })"
        @click="emit('alterar', valor - 1)"
      >
        −
      </button>
      <input
        :id="id"
        type="number"
        inputmode="numeric"
        min="0"
        class="h-12 w-16 rounded-lg border border-line-strong bg-surface text-center text-lg font-bold"
        :value="valor"
        @change="emit('alterar', Number(($event.target as HTMLInputElement).value))"
      />
      <button
        type="button"
        class="flex size-12 items-center justify-center rounded-lg border border-line-strong bg-surface text-2xl font-bold"
        :aria-label="t('ebd.chamada.aumentar', { campo: label })"
        @click="emit('alterar', valor + 1)"
      >
        +
      </button>
    </div>
  </div>
</template>

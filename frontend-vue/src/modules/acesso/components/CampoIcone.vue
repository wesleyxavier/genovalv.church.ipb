<script setup lang="ts">
import { useId } from 'vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { IconName } from '@/shared/components/atoms/icons'

defineOptions({ inheritAttrs: false })

/** Campo com ícone à esquerda, como no design. O rótulo fica disponível ao leitor de tela. */
defineProps<{ label: string; icon: IconName; error?: string; hint?: string }>()
const valor = defineModel<string>({ default: '' })
const id = useId()
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <label :for="id" class="sr-only">{{ label }}</label>
    <div class="relative">
      <span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-muted">
        <AppIcon :name="icon" :size="18" />
      </span>
      <input
        :id="id"
        v-model="valor"
        v-bind="$attrs"
        :placeholder="label"
        :aria-invalid="error ? true : undefined"
        :aria-describedby="error ? `${id}-erro` : hint ? `${id}-hint` : undefined"
        class="min-h-11 w-full rounded-lg border border-line-strong bg-surface py-2 pr-3 pl-10 text-ink disabled:cursor-not-allowed disabled:bg-cream aria-[invalid=true]:border-2 aria-[invalid=true]:border-danger"
      />
    </div>
    <p v-if="hint" :id="`${id}-hint`" class="text-sm text-muted">{{ hint }}</p>
    <p v-if="error" :id="`${id}-erro`" class="flex items-center gap-1.5 text-sm font-medium text-danger">
      <AppIcon name="alert" :size="16" />
      {{ error }}
    </p>
  </div>
</template>

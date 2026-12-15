<script setup lang="ts">
import { ref, useId } from 'vue'

/** Abas WAI-ARIA com setas, Home e End. O conteúdo de cada aba é o slot com o `id` dela. */
const props = defineProps<{ tabs: { id: string; label: string }[]; modelValue: string; label: string }>()
const emit = defineEmits<{ 'update:modelValue': [string] }>()
const base = useId()
const lista = ref<HTMLElement | null>(null)

function aoTeclar(event: KeyboardEvent) {
  const atual = props.tabs.findIndex((tab) => tab.id === props.modelValue)
  const total = props.tabs.length
  const destino = (
    { ArrowRight: (atual + 1) % total, ArrowLeft: (atual - 1 + total) % total, Home: 0, End: total - 1 } as Record<
      string,
      number
    >
  )[event.key]
  if (destino === undefined) return
  event.preventDefault()
  emit('update:modelValue', props.tabs[destino]!.id)
  lista.value?.querySelectorAll<HTMLElement>('[role="tab"]')[destino]?.focus()
}
</script>

<template>
  <div>
    <div ref="lista" role="tablist" :aria-label="label" class="flex gap-1 overflow-x-auto border-b border-line">
      <button
        v-for="tab in tabs"
        :id="`${base}-${tab.id}`"
        :key="tab.id"
        type="button"
        role="tab"
        :aria-selected="tab.id === modelValue"
        :aria-controls="`${base}-painel`"
        :tabindex="tab.id === modelValue ? 0 : -1"
        class="min-h-11 rounded-t-lg border-b-3 px-4 text-sm font-semibold"
        :class="tab.id === modelValue ? 'border-gold bg-surface text-ink' : 'border-transparent text-muted hover:bg-accent-soft'"
        @click="emit('update:modelValue', tab.id)"
        @keydown="aoTeclar"
      >
        {{ tab.label }}
      </button>
    </div>
    <div :id="`${base}-painel`" role="tabpanel" :aria-labelledby="`${base}-${modelValue}`" tabindex="0" class="pt-4">
      <slot :name="modelValue" />
    </div>
  </div>
</template>

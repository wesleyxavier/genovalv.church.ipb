<script setup lang="ts">
import AppIcon from './AppIcon.vue'
import type { IconName } from './icons'

/** Status nunca depende só de cor: ícone e texto. */
const props = withDefaults(defineProps<{ tone?: 'success' | 'warning' | 'danger' | 'neutral'; icon?: IconName }>(), {
  tone: 'neutral',
})

const tons = {
  success: { classe: 'border-transparent bg-accent-soft text-accent-strong', icone: 'check' },
  warning: { classe: 'border-transparent bg-gold-soft text-gold-ink', icone: 'alert' },
  danger: { classe: 'border-transparent bg-danger-soft text-danger', icone: 'alert' },
  neutral: { classe: 'border-line bg-surface text-ink', icone: 'info' },
} as const
</script>

<template>
  <span
    class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-semibold in-[.hc]:border-current"
    :class="tons[props.tone].classe"
  >
    <AppIcon :name="props.icon ?? tons[props.tone].icone" :size="14" />
    <slot />
  </span>
</template>

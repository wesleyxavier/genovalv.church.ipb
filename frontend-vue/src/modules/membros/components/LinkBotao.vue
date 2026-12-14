<script setup lang="ts">
import type { RouteLocationRaw } from 'vue-router'

/** Navegação com aparência de botão. */
withDefaults(defineProps<{ to: RouteLocationRaw; variant?: 'primary' | 'secondary' }>(), { variant: 'primary' })

const variantes = {
  primary: 'bg-brand text-on-brand border-brand hover:bg-green',
  secondary: 'bg-surface text-ink border-line-strong hover:bg-accent-soft',
}
</script>

<template>
  <RouterLink
    :to="to"
    class="inline-flex min-h-11 min-w-11 items-center justify-center gap-2 rounded-lg border px-4 py-2 text-sm font-semibold transition-colors"
    :class="variantes[variant]"
  >
    <slot />
  </RouterLink>
</template>

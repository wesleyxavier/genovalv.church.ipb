<script setup lang="ts">
import { iniciais } from '@/shared/helpers/format'

withDefaults(defineProps<{ nome: string; tone?: 'brand' | 'light'; size?: 'md' | 'lg' }>(), {
  tone: 'brand',
  size: 'md',
})
</script>

<!-- Decorativo: o nome completo aparece em texto ou no rótulo do contêiner. -->
<template>
  <span
    aria-hidden="true"
    class="inline-flex shrink-0 items-center justify-center rounded-full font-bold"
    :class="[
      tone === 'brand' ? 'bg-brand text-on-brand' : 'bg-on-green text-green',
      size === 'lg' ? 'size-16 text-xl' : 'size-10 text-sm',
    ]"
  >
    {{ iniciais(nome) }}
  </span>
</template>

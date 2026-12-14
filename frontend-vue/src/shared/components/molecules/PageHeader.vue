<script setup lang="ts">
defineProps<{ title: string; subtitle?: string }>()
</script>

<!-- `<h1>` à esquerda e ação primária (slot) à direita, como no mockup. -->
<template>
  <div class="mb-5 flex flex-wrap items-start justify-between gap-3">
    <div>
      <h1 class="text-2xl font-extrabold text-ink sm:text-3xl">{{ title }}</h1>
      <p v-if="subtitle" class="mt-1 text-muted">{{ subtitle }}</p>
    </div>
    <slot />
  </div>
</template>

<script setup lang="ts">
/** Pares rótulo e valor da ficha e da exportação. */
defineProps<{ itens: { rotulo: string; valor: string }[] }>()
</script>

<template>
  <dl class="grid gap-x-6 gap-y-4 sm:grid-cols-2">
    <div v-for="item in itens" :key="item.rotulo" class="min-w-0">
      <dt class="text-sm text-muted">{{ item.rotulo }}</dt>
      <dd class="font-semibold break-words text-ink">{{ item.valor }}</dd>
    </div>
  </dl>
</template>

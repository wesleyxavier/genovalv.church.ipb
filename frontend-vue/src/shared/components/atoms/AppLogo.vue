<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 32 })
</script>

<!-- Livro aberto e cruz do mockup. Decorativo: o nome do produto é texto ao lado. -->
<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 64 56"
    aria-hidden="true"
    focusable="false"
    class="shrink-0 text-gold-on-dark"
    fill="currentColor"
  >
    <path d="M29.5 1h5v8h8v5h-8v18h-5V14h-8V9h8z" />
    <path d="M2 24c11-3 21 0 28 7v22c-7-6-17-8-28-6zM62 24c-11-3-21 0-28 7v22c7-6 17-8 28-6z" />
  </svg>
</template>

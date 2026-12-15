<script setup lang="ts">
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

function pular() {
  document.getElementById('conteudo')?.focus()
}
</script>

<template>
  <a
    href="#conteudo"
    class="sr-only z-[60] rounded-lg bg-gold-soft font-bold text-ink focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:px-4 focus:py-3"
    @click.prevent="pular"
  >
    {{ t('common.pularConteudo') }}
  </a>
</template>

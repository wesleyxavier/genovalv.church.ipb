<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import AppLogo from '@/shared/components/atoms/AppLogo.vue'

const { t } = useI18n()
</script>

<!-- Painel verde da tela de acesso: marca, lema e silhueta de uma capela entre pinheiros. -->
<template>
  <header class="on-dark relative flex flex-col items-center justify-center overflow-hidden bg-linear-to-b from-brand to-green px-6 pt-6 pb-5 text-center text-on-green md:w-2/5 md:pb-44">
    <AppLogo :size="72" />
    <p class="mt-3 text-3xl leading-none font-extrabold md:text-5xl">
      Genova{{ ' ' }}<br class="hidden md:block" />
      <span class="text-gold-on-dark">Church</span>
    </p>
    <p class="mt-3 font-serif text-lg italic md:mt-5 md:text-xl">{{ t('acesso.lema') }}</p>
    <svg viewBox="0 0 400 130" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false" class="absolute inset-x-0 bottom-0 hidden h-44 w-full text-accent opacity-45 md:block" fill="currentColor">
      <path d="M8 130l20-62 20 62zM34 130l24-84 24 84zM318 130l24-84 24 84zM352 130l20-62 20 62z" />
      <path d="M140 130V84l38-24V42h-8v-6h8v-10h6v10h8v6h-8v18l38 24v46h-24v-22a11 11 0 0 0-22 0v22zM100 130v-28l22-13 22 13v28zM224 130v-28l22-13 22 13v28z" />
      <path d="M0 122c70-12 130 6 200 0s140-12 200 0v8H0z" />
    </svg>
  </header>
</template>

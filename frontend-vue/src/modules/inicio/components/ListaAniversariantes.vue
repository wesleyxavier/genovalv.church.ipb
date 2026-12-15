<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { Aniversariante } from '../repository/painel.repository'
import { diaDaSemana, diaDoMes } from '../use-cases/painel'

defineProps<{ itens: Aniversariante[] }>()
const { t } = useI18n()
</script>

<template>
  <ul class="divide-y divide-line">
    <li v-for="pessoa in itens" :key="pessoa.id" class="flex items-center gap-3 py-2.5">
      <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-gold-soft font-bold text-gold-ink tabular-nums">
        {{ diaDoMes(pessoa.data) }}
      </span>
      <span class="min-w-0 flex-1">
        <span class="block font-bold text-ink">{{ pessoa.nome }}</span>
        <span class="block text-sm text-muted">
          {{ t('inicio.aniversariantes.linha', { semana: diaDaSemana(pessoa.data), idade: pessoa.idade }) }}
        </span>
      </span>
      <span class="text-accent" aria-hidden="true"><AppIcon name="gift" /></span>
    </li>
  </ul>
</template>

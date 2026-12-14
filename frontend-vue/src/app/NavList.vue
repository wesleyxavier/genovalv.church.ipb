<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { MenuItem } from '@/shared/types/module'
import { ativo } from './ativo'

defineProps<{ itens: MenuItem[]; saindo: boolean }>()
const emit = defineEmits<{ sair: []; navegar: [] }>()
const { t } = useI18n()
const route = useRoute()
</script>

<template>
  <ul class="flex flex-col gap-0.5">
    <li v-for="item in itens" :key="item.to">
      <RouterLink
        :to="item.to"
        :aria-current="ativo(route.path, item.to) ? 'page' : undefined"
        class="flex min-h-11 items-center gap-3 border-l-4 px-4 text-sm font-semibold"
        :class="ativo(route.path, item.to) ? 'border-gold bg-green-active' : 'border-transparent hover:bg-green-active'"
        @click="emit('navegar')"
      >
        <AppIcon :name="item.icon" />
        {{ t(item.labelKey) }}
      </RouterLink>
    </li>
    <li>
      <button
        type="button"
        class="flex min-h-11 w-full items-center gap-3 border-l-4 border-transparent px-4 text-left text-sm font-semibold hover:bg-green-active"
        :disabled="saindo"
        @click="emit('sair')"
      >
        <AppIcon name="logout" />
        {{ t('shell.sair') }}
      </button>
    </li>
  </ul>
</template>

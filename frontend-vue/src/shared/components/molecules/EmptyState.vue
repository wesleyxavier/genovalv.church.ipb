<script setup lang="ts">
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { IconName } from '@/shared/components/atoms/icons'

withDefaults(defineProps<{ title: string; description?: string; icon?: IconName }>(), { icon: 'info' })
</script>

<template>
  <div class="flex flex-col items-center gap-3 px-4 py-10 text-center">
    <span class="flex size-16 items-center justify-center rounded-full bg-accent-soft text-accent-strong">
      <AppIcon :name="icon" :size="32" />
    </span>
    <p class="text-lg font-bold text-ink">{{ title }}</p>
    <p v-if="description" class="max-w-md text-muted">{{ description }}</p>
    <slot />
  </div>
</template>

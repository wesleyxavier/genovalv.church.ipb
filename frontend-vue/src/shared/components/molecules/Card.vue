<script setup lang="ts">
import { useId } from 'vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { IconName } from '@/shared/components/atoms/icons'

withDefaults(defineProps<{ title?: string; icon?: IconName; tone?: 'default' | 'success' | 'warning' }>(), {
  tone: 'default',
})

const id = useId()
const tons = {
  default: 'bg-surface border-line',
  success: 'bg-accent-soft border-line',
  warning: 'bg-gold-soft border-line',
}
</script>

<template>
  <component
    :is="title ? 'section' : 'div'"
    :aria-labelledby="title ? id : undefined"
    class="rounded-xl border p-4 shadow-sm sm:p-5"
    :class="tons[tone]"
  >
    <h2 v-if="title" :id="id" class="mb-3 flex items-center gap-2 text-base font-bold text-ink">
      <span v-if="icon" class="text-accent"><AppIcon :name="icon" /></span>
      {{ title }}
    </h2>
    <slot />
  </component>
</template>

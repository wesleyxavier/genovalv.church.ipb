<script setup lang="ts">
import { ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import { useFocusTrap } from '@/shared/composables/useFocusTrap'

const props = defineProps<{ open: boolean; title: string }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const id = useId()
const painel = ref<HTMLElement | null>(null)

useFocusTrap(painel, () => props.open, () => emit('close'))
</script>

<template>
  <Teleport to="body">
    <!-- eslint-disable-next-line vuejs-accessibility/click-events-have-key-events, vuejs-accessibility/no-static-element-interactions -->
    <div v-if="open" class="fixed inset-0 z-50 flex items-end justify-center bg-black/60 p-3 sm:items-center" @click.self="emit('close')">
      <div
        ref="painel"
        role="dialog"
        aria-modal="true"
        :aria-labelledby="id"
        tabindex="-1"
        class="max-h-[90vh] w-full max-w-lg overflow-y-auto rounded-xl border border-line bg-surface p-5 text-ink shadow-xl"
      >
        <div class="mb-3 flex items-start justify-between gap-3">
          <h2 :id="id" class="text-lg font-bold">{{ title }}</h2>
          <button type="button" class="flex size-11 items-center justify-center rounded-lg hover:bg-accent-soft" :aria-label="t('common.fechar')" @click="emit('close')">
            <AppIcon name="close" />
          </button>
        </div>
        <slot />
        <div v-if="$slots.footer" class="mt-5 flex flex-wrap justify-end gap-3">
          <slot name="footer" />
        </div>
      </div>
    </div>
  </Teleport>
</template>

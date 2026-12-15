<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import AppLogo from '@/shared/components/atoms/AppLogo.vue'
import { useFocusTrap } from '@/shared/composables/useFocusTrap'

/** Painel lateral modal usado pela navegação no celular. */
const props = defineProps<{ open: boolean; label: string }>()
const emit = defineEmits<{ close: [] }>()
const { t } = useI18n()
const painel = ref<HTMLElement | null>(null)

useFocusTrap(painel, () => props.open, () => emit('close'))
</script>

<template>
  <Teleport to="body">
    <!-- eslint-disable-next-line vuejs-accessibility/click-events-have-key-events, vuejs-accessibility/no-static-element-interactions -->
    <div v-if="open" class="fixed inset-0 z-50 bg-black/60" @click.self="emit('close')">
      <div
        ref="painel"
        role="dialog"
        aria-modal="true"
        :aria-label="label"
        tabindex="-1"
        class="on-dark flex h-full w-72 max-w-[85vw] flex-col overflow-y-auto border-r border-gold/40 bg-green py-3 text-on-green"
      >
        <div class="mb-2 flex items-center justify-between gap-3 border-b border-gold/30 pr-3 pb-2 pl-4">
          <p class="flex items-center gap-2 text-lg font-extrabold">
            <AppLogo :size="30" />
            <span>Genova <span class="text-gold-on-dark">Church</span></span>
          </p>
          <button type="button" class="flex size-11 items-center justify-center rounded-lg hover:bg-green-active" :aria-label="t('common.fechar')" @click="emit('close')">
            <AppIcon name="close" />
          </button>
        </div>
        <slot />
      </div>
    </div>
  </Teleport>
</template>

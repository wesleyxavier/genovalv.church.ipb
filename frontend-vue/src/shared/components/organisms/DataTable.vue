<script setup lang="ts" generic="T extends object">
import { useI18n } from 'vue-i18n'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'

export interface Column {
  key: string
  label: string
  align?: 'left' | 'right'
}

/** Tabela real com rolagem focável. Personalize células com o slot `cell-<key>`. */
const props = defineProps<{
  columns: Column[]
  rows: T[]
  rowKey: keyof T & string
  caption: string
  loading?: boolean
  emptyTitle?: string
}>()
const { t } = useI18n()

const valor = (row: T, key: string) => (row as Record<string, unknown>)[key]
</script>

<template>
  <p v-if="props.loading" role="status" class="py-6 text-center text-muted">{{ t('common.carregando') }}</p>
  <EmptyState v-else-if="!rows.length" :title="emptyTitle ?? t('common.semRegistros')" />
  <!-- eslint-disable-next-line vuejs-accessibility/no-static-element-interactions -->
  <div v-else role="region" :aria-label="caption" tabindex="0" class="overflow-x-auto rounded-xl border border-line bg-surface">
    <table class="w-full min-w-max border-collapse text-sm">
      <caption class="sr-only">{{ caption }}</caption>
      <thead class="bg-cream">
        <tr>
          <th
            v-for="column in columns"
            :key="column.key"
            scope="col"
            class="px-4 py-3 font-bold text-ink"
            :class="column.align === 'right' ? 'text-right' : 'text-left'"
          >
            {{ column.label }}
          </th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in rows" :key="String(row[rowKey])" class="border-t border-line">
          <td
            v-for="column in columns"
            :key="column.key"
            class="px-4 py-3 text-ink"
            :class="column.align === 'right' ? 'text-right tabular-nums' : 'text-left'"
          >
            <slot :name="`cell-${column.key}`" :row="row">{{ valor(row, column.key) }}</slot>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

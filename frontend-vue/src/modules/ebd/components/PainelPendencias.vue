<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { formatarData } from '@/shared/helpers/format'
import { ebdDeps, tradutor } from '../deps'
import { usePendenciasViewModel } from '../viewmodels/usePendencias.viewmodel'

const emit = defineEmits<{ descartado: [] }>()
const { t, te } = useI18n()
const { itens, enviando, descartando, carregar, enviar, confirmarDescarte, encerrar } = usePendenciasViewModel({
  deps: ebdDeps,
  tr: tradutor,
  aoDescartar: () => emit('descartado'),
})
onMounted(carregar)
onUnmounted(encerrar)

const motivo = (codigo?: string) => t(te(`errors.${codigo}`) ? `errors.${codigo}` : 'ebd.pendencias.erroDesconhecido')
</script>

<template>
  <Card v-if="itens.length" tone="warning" icon="clock" :title="t('ebd.pendencias.titulo')" class="mb-4">
    <ul class="flex flex-col gap-3">
      <li v-for="item in itens" :key="item.id" class="rounded-lg border border-line bg-surface p-3">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <p class="font-semibold">{{ item.classeNome || t('ebd.pendencias.chamada') }} · {{ formatarData(item.data) }}</p>
          <StatusTag v-if="item.status === 'falhou'" tone="danger">{{ t('ebd.chamada.estados.falhou') }}</StatusTag>
          <StatusTag v-else tone="warning" icon="clock">{{ t('ebd.chamada.estados.pendente') }}</StatusTag>
        </div>
        <p v-if="item.status === 'falhou'" class="mt-1 text-sm text-danger">{{ motivo(item.errorCode) }}</p>
        <div v-if="item.status === 'falhou'" class="mt-3 flex flex-wrap gap-2">
          <RouterLink
            :to="`/ebd/${item.classeId}/chamada?data=${item.data}`"
            class="inline-flex min-h-11 items-center rounded-lg border border-line-strong px-4 text-sm font-semibold"
          >
            {{ t('ebd.pendencias.corrigir') }}
          </RouterLink>
          <AppButton variant="secondary" :loading="enviando" @click="enviar(item.id)">{{ t('ebd.pendencias.tentar') }}</AppButton>
          <AppButton variant="danger" @click="descartando = item">{{ t('ebd.pendencias.descartar') }}</AppButton>
        </div>
      </li>
    </ul>
    <p class="mt-3 text-sm">{{ t('ebd.pendencias.orientacao') }}</p>
    <AppButton variant="secondary" class="mt-3 w-full sm:w-auto" :loading="enviando" @click="enviar()">
      {{ t('ebd.pendencias.enviarAgora') }}
    </AppButton>
  </Card>

  <Modal :open="descartando !== null" :title="t('ebd.pendencias.confirmarTitulo')" @close="descartando = null">
    <p>{{ t('ebd.pendencias.confirmarTexto') }}</p>
    <template #footer>
      <AppButton variant="secondary" @click="descartando = null">{{ t('ebd.cancelar') }}</AppButton>
      <AppButton variant="danger" @click="confirmarDescarte">{{ t('ebd.pendencias.descartar') }}</AppButton>
    </template>
  </Modal>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Pagination from '@/shared/components/molecules/Pagination.vue'
import { api } from '@/shared/http/apiClient'
import { createEventosRepository } from '../repository/eventos.repository'
import { quando, situacaoDaInscricao } from '../use-cases/agenda'
import { useInscricoesViewModel } from '../viewmodels/useInscricoes.viewmodel'

const { t, te } = useI18n()
const { itens, total, pagina, tamanho, carregando, erro, carregar } = useInscricoesViewModel({
  repo: createEventosRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(() => carregar())
const tons = { CONFIRMADA: 'success', CANCELADO: 'danger', ENCERRADO: 'neutral' } as const
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <RouterLink to="/eventos" class="mb-2 inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong">
      <span aria-hidden="true">←</span> {{ t('eventos.voltar') }}
    </RouterLink>
    <PageHeader :title="t('eventos.inscricoes.title')" />
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
    <Card v-else-if="!itens.length">
      <EmptyState :title="t('eventos.inscricoes.vazio')" icon="calendar" />
    </Card>
    <ul v-else class="flex flex-col gap-3">
      <li v-for="evento in itens" :key="evento.id">
        <Card>
          <div class="flex flex-wrap items-start gap-3">
            <span class="text-accent"><AppIcon name="event" :size="22" /></span>
            <div class="min-w-0 flex-1">
              <h2 class="font-bold break-words text-ink">{{ evento.titulo }}</h2>
              <p class="text-sm text-muted">{{ quando(evento) }}</p>
            </div>
            <StatusTag :tone="tons[situacaoDaInscricao(evento)]">
              {{ t(`eventos.inscricoes.situacoes.${situacaoDaInscricao(evento)}`) }}
            </StatusTag>
          </div>
          <div class="flex justify-end">
            <RouterLink :to="`/eventos/${evento.id}`" class="inline-flex min-h-11 items-center gap-1 rounded-lg text-sm font-semibold text-accent-strong">
              {{ t('eventos.inscricoes.verDetalhes') }} <span aria-hidden="true">→</span>
            </RouterLink>
          </div>
        </Card>
      </li>
    </ul>
    <Pagination v-if="total > tamanho" :page="pagina" :page-size="tamanho" :total="total" @update:page="carregar" />
  </div>
</template>

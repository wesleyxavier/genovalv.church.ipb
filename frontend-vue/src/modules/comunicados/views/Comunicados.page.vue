<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Pagination from '@/shared/components/molecules/Pagination.vue'
import { formatarData } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import { createComunicadosRepository } from '../repository/comunicados.repository'
import { tomDaSituacao } from '../use-cases/comunicados'
import { useComunicadosViewModel } from '../viewmodels/useComunicados.viewmodel'

const { t, te } = useI18n()
const { itens, total, pagina, tamanho, carregando, gerencia, erro, carregar } = useComunicadosViewModel({
  repo: createComunicadosRepository(api),
  session,
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(() => carregar())
const cores = ['bg-accent-soft text-accent-strong', 'bg-gold-soft text-gold-ink']
</script>

<template>
  <div class="mx-auto max-w-3xl">
    <PageHeader :title="t('comunicados.title')">
      <LinkBotao v-if="gerencia" to="/comunicados/novo">
        <span aria-hidden="true">+</span> {{ t('comunicados.novoAviso') }}
      </LinkBotao>
    </PageHeader>
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
    <Card v-else-if="!itens.length">
      <EmptyState :title="t('comunicados.vazio')" icon="megaphone" />
    </Card>
    <ul v-else class="flex flex-col gap-3">
      <li v-for="(item, indice) in itens" :key="item.id">
        <RouterLink
          :to="`/comunicados/${item.id}`"
          class="flex min-h-16 flex-wrap items-center gap-3 rounded-xl border border-line bg-surface p-3 shadow-sm hover:border-accent sm:p-4"
        >
          <span class="flex size-11 shrink-0 items-center justify-center rounded-full" :class="cores[indice % cores.length]">
            <AppIcon name="megaphone" :size="22" />
          </span>
          <span class="min-w-0 flex-1">
            <span class="block font-bold break-words text-ink">{{ item.titulo }}</span>
            <span class="block text-sm text-muted">
              {{ item.data_publicacao ? t('comunicados.publicadoEm', { data: formatarData(item.data_publicacao) }) : t('comunicados.semData') }}
            </span>
          </span>
          <StatusTag v-if="item.novo" tone="warning" icon="info">{{ t('comunicados.novo') }}</StatusTag>
          <StatusTag v-if="gerencia" :tone="tomDaSituacao(item.situacao)">{{ t(`comunicados.situacoes.${item.situacao}`) }}</StatusTag>
        </RouterLink>
      </li>
    </ul>
    <Pagination v-if="total > tamanho" :page="pagina" :page-size="tamanho" :total="total" @update:page="carregar" />
  </div>
</template>

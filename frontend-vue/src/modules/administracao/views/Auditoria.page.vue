<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Pagination from '@/shared/components/molecules/Pagination.vue'
import { formatarDataHora } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { createAdministracaoRepository } from '../repository/administracao.repository'
import { PERIODOS, textoDaAcao } from '../use-cases/administracao'
import { useAuditoriaViewModel } from '../viewmodels/useAuditoria.viewmodel'

const { t, te } = useI18n()
const { filtro, autores, itens, total, pagina, tamanho, carregando, erro, carregar, iniciar } = useAuditoriaViewModel({
  repo: createAdministracaoRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(iniciar)
const acao = (codigo: string) => textoDaAcao(codigo, (chave) => t(chave), te)
</script>

<template>
  <div class="mx-auto max-w-3xl">
    <PageHeader :title="t('administracao.auditoria.title')" />

    <div class="mb-4 grid grid-cols-2 gap-3">
      <FormField v-slot="attrs" :label="t('administracao.auditoria.usuario')">
        <select v-bind="attrs" v-model="filtro.usuario" @change="carregar()">
          <option value="">{{ t('administracao.auditoria.todos') }}</option>
          <option v-for="autor in autores" :key="autor.id" :value="autor.id">{{ autor.nome }}</option>
        </select>
      </FormField>
      <FormField v-slot="attrs" :label="t('administracao.auditoria.periodo')">
        <select v-bind="attrs" v-model="filtro.dias" @change="carregar()">
          <option v-for="dias in PERIODOS" :key="dias" :value="dias">{{ t(`administracao.auditoria.periodos.${dias}`) }}</option>
        </select>
      </FormField>
    </div>

    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
    <Card v-else-if="!erro">
      <EmptyState v-if="!itens.length" icon="history" :title="t('administracao.auditoria.vazio')" />
      <ul v-else :aria-label="t('administracao.auditoria.lista')" class="divide-y divide-line text-sm">
        <li v-for="registro in itens" :key="registro.id" class="grid gap-x-3 py-2.5 sm:grid-cols-[1fr_1.4fr_9rem]">
          <span class="font-bold text-ink">{{ registro.usuario }}</span>
          <span class="text-ink">{{ acao(registro.acao) }}</span>
          <time :datetime="registro.em" class="text-muted tabular-nums sm:text-right">{{ formatarDataHora(registro.em) }}</time>
        </li>
      </ul>
    </Card>
    <Pagination v-if="total > tamanho" :page="pagina" :page-size="tamanho" :total="total" @update:page="carregar" />
  </div>
</template>

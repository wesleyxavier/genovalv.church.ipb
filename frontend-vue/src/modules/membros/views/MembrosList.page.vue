<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Pagination from '@/shared/components/molecules/Pagination.vue'
import DataTable from '@/shared/components/organisms/DataTable.vue'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import ErroMensagem from '../components/ErroMensagem.vue'
import LinkBotao from '../components/LinkBotao.vue'
import Situacao from '../components/Situacao.vue'
import { createMembrosRepository } from '../repository/membros.repository'
import { VINCULOS } from '../use-cases/membros'
import { useMembrosListViewModel } from '../viewmodels/useMembrosList.viewmodel'

const { t, te } = useI18n()
const { filtro, itens, total, pagina, tamanho, carregando, erro, gerencia, proprioId, carregar, buscar } =
  useMembrosListViewModel({
    repo: createMembrosRepository(api),
    session,
    tr: { t: (key, params) => t(key, params ?? {}), te },
  })
onMounted(() => carregar())

const colunas = computed(() => [
  { key: 'nome', label: t('membros.campos.nome') },
  { key: 'situacao', label: t('membros.campos.situacao') },
  ...(gerencia.value ? [{ key: 'familia', label: t('membros.campos.familia') }] : []),
  { key: 'perfil', label: t('membros.campos.perfil') },
  ...(gerencia.value
    ? [
        { key: 'cpf_mascarado', label: t('membros.campos.cpf') },
      ]
    : []),
])
</script>

<template>
  <PageHeader :title="t('membros.title')">
    <div class="flex flex-wrap gap-3">
      <LinkBotao :to="`/membros/${proprioId}`" variant="secondary">{{ t('membros.lista.meuCadastro') }}</LinkBotao>
      <LinkBotao v-if="gerencia" to="/membros/novo">
        <span aria-hidden="true">+</span> {{ t('membros.lista.novo') }}
      </LinkBotao>
    </div>
  </PageHeader>

  <form role="search" class="mb-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-[1fr_10rem_10rem_auto] lg:items-end" @submit.prevent="buscar">
    <FormField v-slot="attrs" class="sm:col-span-2 lg:col-span-1" :label="gerencia ? t('membros.lista.buscaComEmail') : t('membros.lista.buscaNome')">
      <input v-bind="attrs" v-model="filtro.q" type="search" maxlength="120" autocomplete="off" />
    </FormField>
    <FormField v-slot="attrs" :label="t('membros.campos.situacao')">
      <select v-bind="attrs" v-model="filtro.situacao" @change="buscar">
        <option value="todos">{{ t('membros.lista.todos') }}</option>
        <option value="ativos">{{ t('membros.lista.ativos') }}</option>
        <option value="inativos">{{ t('membros.lista.inativos') }}</option>
      </select>
    </FormField>
    <FormField v-slot="attrs" :label="t('membros.campos.vinculo')">
      <select v-bind="attrs" v-model="filtro.vinculo" @change="buscar">
        <option value="">{{ t('membros.lista.todos') }}</option>
        <option v-for="vinculo in VINCULOS" :key="vinculo" :value="vinculo">{{ t(`membros.vinculos.${vinculo}`) }}</option>
      </select>
    </FormField>
    <AppButton type="submit" variant="secondary" class="sm:col-span-2 lg:col-span-1">{{ t('membros.lista.buscar') }}</AppButton>
  </form>

  <ErroMensagem :erro="erro" />

  <DataTable
    :columns="colunas"
    :rows="itens"
    row-key="id"
    :caption="t('membros.lista.legenda')"
    :loading="carregando"
    :empty-title="t('membros.lista.vazio')"
  >
    <template #cell-nome="{ row }">
      <RouterLink :to="`/membros/${row.id}`" class="flex min-h-11 items-center gap-3 rounded-lg font-semibold text-accent-strong underline-offset-4 hover:underline">
        <Avatar :nome="row.nome_completo" />
        <span class="flex flex-col">
          {{ row.nome_completo }}
          <span v-if="row.email" class="text-sm font-normal text-muted">{{ row.email }}</span>
        </span>
      </RouterLink>
    </template>
    <template #cell-situacao="{ row }"><Situacao :vinculo="row.vinculo" :ativo="row.ativo" /></template>
    <template #cell-familia="{ row }">{{ row.familia ?? '—' }}</template>
    <template #cell-perfil="{ row }">{{ t(`common.perfis.${row.perfil}`) }}</template>
  </DataTable>
  <Pagination v-if="total > tamanho" :page="pagina" :page-size="tamanho" :total="total" @update:page="carregar" />
</template>

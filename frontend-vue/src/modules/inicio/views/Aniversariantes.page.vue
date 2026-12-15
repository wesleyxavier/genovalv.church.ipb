<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { api } from '@/shared/http/apiClient'
import ListaAniversariantes from '../components/ListaAniversariantes.vue'
import { createPainelRepository } from '../repository/painel.repository'
import { MESES, nomeDoMes } from '../use-cases/painel'
import { useAniversariantesViewModel } from '../viewmodels/useAniversariantes.viewmodel'

const { t, te } = useI18n()
const { mes, itens, carregando, erro, carregar } = useAniversariantesViewModel({
  repo: createPainelRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(() => carregar())
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <PageHeader :title="t('inicio.aniversariantes.title')">
      <FormField v-slot="attrs" :label="t('inicio.aniversariantes.mes')" class="w-44">
        <select v-bind="attrs" :value="mes" @change="carregar(Number(($event.target as HTMLSelectElement).value))">
          <option v-for="numero in MESES" :key="numero" :value="numero">{{ nomeDoMes(numero) }}</option>
        </select>
      </FormField>
    </PageHeader>
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
    <Card v-else-if="!erro">
      <EmptyState v-if="!itens.length" icon="gift" :title="t('inicio.aniversariantes.vazio')" />
      <ListaAniversariantes v-else :itens="itens" />
    </Card>
  </div>
</template>

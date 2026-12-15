<script setup lang="ts">
import { nextTick, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { formatarCentavos } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import Avisos from '../components/Avisos.vue'
import { estaOnline, financeiroRepo, tradutor } from '../deps'
import { useCompromissosViewModel } from '../viewmodels/useCompromissos.viewmodel'

const { t } = useI18n()
const online = useOnline()
const vm = useCompromissosViewModel({ repo: financeiroRepo, session, tr: tradutor, online: estaOnline })
const { itens, total, carregando, aberto, editando, form, ocupado, erro, erros, gerencia } = vm
onMounted(vm.carregar)

const formulario = useTemplateRef<HTMLFormElement>('formulario')
async function salvar() {
  if (await vm.salvar()) return
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
</script>

<template>
  <RouterLink to="/financeiro" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('financeiro.voltar') }}
  </RouterLink>
  <PageHeader :title="t('financeiro.compromissos.title')" :subtitle="t('financeiro.compromissos.total', { valor: formatarCentavos(total) })">
    <AppButton v-if="gerencia" :disabled="!online" @click="vm.abrir()">
      <span aria-hidden="true">+</span> {{ t('financeiro.compromissos.novo') }}
    </AppButton>
  </PageHeader>
  <Avisos :erro="aberto ? null : erro" :online="online" />
  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else-if="!itens.length">
    <EmptyState icon="group" :title="t('financeiro.compromissos.vazio')" />
  </Card>
  <ul v-else class="flex flex-col gap-3">
    <li v-for="c in itens" :key="c.id" class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-line bg-surface p-4 shadow-sm" data-testid="compromisso">
      <div class="min-w-0">
        <p class="font-bold">{{ c.missionario_nome }}</p>
        <p class="text-sm text-muted">{{ c.campo_missionario }}</p>
        <p class="font-semibold tabular-nums">{{ t('financeiro.compromissos.porMes', { valor: formatarCentavos(c.valor_mensal_centavos) }) }}</p>
      </div>
      <div class="flex items-center gap-2">
        <StatusTag v-if="!c.ativo" tone="warning">{{ t('financeiro.compromissos.inativo') }}</StatusTag>
        <AppButton v-if="gerencia" variant="secondary" :disabled="!online" :aria-label="t('financeiro.compromissos.editarDe', { nome: c.missionario_nome })" @click="vm.abrir(c)">
          {{ t('financeiro.compromissos.editar') }}
        </AppButton>
      </div>
    </li>
  </ul>

  <Modal :open="aberto" :title="t(editando ? 'financeiro.compromissos.editarTitulo' : 'financeiro.compromissos.novo')" @close="aberto = false">
    <form ref="formulario" novalidate class="flex flex-col gap-3" @submit.prevent="salvar">
      <p v-if="erro" class="flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
        <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
      </p>
      <FormField v-slot="attrs" :label="t('financeiro.compromissos.nome')" :error="erros.missionario_nome && t(erros.missionario_nome)" required>
        <input v-bind="attrs" v-model="form.missionario_nome" type="text" maxlength="100" autocomplete="off" />
      </FormField>
      <FormField v-slot="attrs" :label="t('financeiro.compromissos.campo')" :error="erros.campo_missionario && t(erros.campo_missionario)" required>
        <input v-bind="attrs" v-model="form.campo_missionario" type="text" maxlength="100" autocomplete="off" />
      </FormField>
      <FormField v-slot="attrs" :label="t('financeiro.compromissos.valor')" :error="erros.valor_mensal_centavos && t(erros.valor_mensal_centavos)" :hint="t('financeiro.compromissos.aviso')" required>
        <input v-bind="attrs" v-model="form.valorTexto" type="text" inputmode="decimal" autocomplete="off" placeholder="0,00" />
      </FormField>
      <label class="flex min-h-11 items-center gap-3 text-sm font-semibold">
        <input v-model="form.ativo" type="checkbox" class="size-5" /> {{ t('financeiro.compromissos.ativo') }}
      </label>
      <div class="flex flex-wrap justify-end gap-3">
        <AppButton variant="secondary" @click="aberto = false">{{ t('financeiro.cancelar') }}</AppButton>
        <AppButton type="submit" :loading="ocupado" :disabled="!online">{{ t('financeiro.compromissos.salvar') }}</AppButton>
      </div>
    </form>
  </Modal>
</template>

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
import Pagination from '@/shared/components/molecules/Pagination.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { formatarCentavos, formatarDataHora } from '@/shared/helpers/format'
import { uuidv7 } from '@/shared/helpers/uuid'
import { session } from '@/shared/session/session'
import Avisos from '../components/Avisos.vue'
import { baixar, estaOnline, financeiroRepo, tradutor } from '../deps'
import { rotuloCategoria, valorComSinal } from '../use-cases/financeiro'
import { useLancamentosViewModel } from '../viewmodels/useLancamentos.viewmodel'

const { t } = useI18n()
const online = useOnline()
const vm = useLancamentosViewModel({
  repo: financeiroRepo,
  session,
  tr: tradutor,
  agora: () => new Date(),
  online: estaOnline,
  gerarChave: () => uuidv7(),
  baixar,
})
const { mesAtual, filtro, fundos, itens, total, tamanho, carregando, ocupado, erro, erros, lanca, estornando, justificativa } = vm
onMounted(vm.carregar)

const formulario = useTemplateRef<HTMLFormElement>('formulario')
async function estornar() {
  if (await vm.estornar()) return
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
const valor = (e: Event) => (e.target as HTMLInputElement | HTMLSelectElement).value
</script>

<template>
  <RouterLink to="/financeiro" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('financeiro.voltar') }}
  </RouterLink>
  <PageHeader :title="t('financeiro.lancamentos.title')">
    <RouterLink v-if="lanca" to="/financeiro/novo" class="inline-flex min-h-11 items-center justify-center gap-2 rounded-lg border border-brand bg-brand px-4 text-sm font-semibold text-on-brand">
      <span aria-hidden="true">+</span> {{ t('financeiro.lancamentos.novo') }}
    </RouterLink>
  </PageHeader>
  <Avisos :erro="estornando ? null : erro" :online="online" />

  <div class="mb-4 grid gap-3 sm:grid-cols-3">
    <FormField v-slot="attrs" :label="t('financeiro.mes')">
      <input v-bind="attrs" type="month" :max="mesAtual" :value="filtro.competencia" @change="vm.filtrar('competencia', valor($event))" />
    </FormField>
    <FormField v-slot="attrs" :label="t('financeiro.lancamentos.fundo')">
      <select v-bind="attrs" :value="filtro.fundo_id" @change="vm.filtrar('fundo_id', valor($event))">
        <option value="">{{ t('financeiro.lancamentos.todos') }}</option>
        <option v-for="f in fundos" :key="f.id" :value="f.id">{{ f.nome }}</option>
      </select>
    </FormField>
    <FormField v-slot="attrs" :label="t('financeiro.lancamentos.tipo')">
      <select v-bind="attrs" :value="filtro.tipo" @change="vm.filtrar('tipo', valor($event))">
        <option value="">{{ t('financeiro.lancamentos.todos') }}</option>
        <option v-for="tipo in ['ENTRADA', 'SAIDA', 'ESTORNO']" :key="tipo" :value="tipo">{{ t(`financeiro.tipos.${tipo}`) }}</option>
      </select>
    </FormField>
  </div>

  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else-if="!itens.length">
    <EmptyState icon="money" :title="t('financeiro.lancamentos.vazio')" />
  </Card>
  <ul v-else class="flex flex-col gap-3">
    <li v-for="l in itens" :key="l.id" class="rounded-xl border border-line bg-surface p-4 shadow-sm" data-testid="lancamento">
      <div class="flex items-start justify-between gap-3">
        <div class="min-w-0">
          <p class="font-bold break-words">{{ l.descricao }}</p>
          <p class="text-sm text-muted">{{ rotuloCategoria(l.categoria, tradutor) }} · {{ l.fundo_nome }}</p>
        </div>
        <p class="text-right font-extrabold whitespace-nowrap tabular-nums" :class="valorComSinal(l) < 0 ? 'text-danger' : 'text-accent-strong'">
          {{ formatarCentavos(valorComSinal(l)) }}
        </p>
      </div>
      <p class="mt-1 text-xs text-muted">{{ t('financeiro.lancamentos.por', { nome: l.autor_nome, data: formatarDataHora(l.created_at) }) }}</p>
      <p v-if="l.membro_nome" class="text-xs text-muted">{{ t('financeiro.lancamentos.contribuinte', { nome: l.membro_nome }) }}</p>
      <div class="mt-2 flex flex-wrap items-center gap-2">
        <StatusTag :tone="l.tipo === 'ENTRADA' ? 'success' : l.tipo === 'SAIDA' ? 'warning' : 'danger'" :icon="l.tipo === 'ENTRADA' ? 'arrowDown' : l.tipo === 'SAIDA' ? 'arrowUp' : 'alert'">
          {{ t(`financeiro.tipos.${l.tipo}`) }}
        </StatusTag>
        <StatusTag v-if="l.estornado" tone="danger">{{ t('financeiro.lancamentos.jaEstornado') }}</StatusTag>
        <span class="flex-1"></span>
        <AppButton
          v-if="l.tem_comprovante"
          variant="ghost"
          :disabled="!online || ocupado"
          :aria-label="t('financeiro.lancamentos.comprovanteDe', { descricao: l.descricao })"
          @click="vm.comprovante(l)"
        >
          {{ t('financeiro.lancamentos.comprovante') }}
        </AppButton>
        <AppButton
          v-if="lanca && l.tipo !== 'ESTORNO' && !l.estornado"
          variant="ghost"
          :disabled="!online"
          :aria-label="t('financeiro.lancamentos.estornarDe', { descricao: l.descricao })"
          @click="vm.abrirEstorno(l)"
        >
          {{ t('financeiro.lancamentos.estornar') }}
        </AppButton>
      </div>
    </li>
  </ul>
  <Pagination v-if="total > tamanho" :page="filtro.page" :page-size="tamanho" :total="total" @update:page="vm.paginar" />

  <Modal :open="Boolean(estornando)" :title="t('financeiro.lancamentos.estornoTitulo')" @close="vm.abrirEstorno(null)">
    <form v-if="estornando" ref="formulario" novalidate class="flex flex-col gap-3" @submit.prevent="estornar">
      <p class="text-sm">{{ t('financeiro.lancamentos.estornoTexto', { valor: formatarCentavos(estornando.valor_centavos), descricao: estornando.descricao }) }}</p>
      <p v-if="erro" class="flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
        <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
      </p>
      <FormField v-slot="attrs" :label="t('financeiro.lancamentos.justificativa')" :hint="t('financeiro.lancamentos.justificativaAjuda')" :error="erros.justificativa && t(erros.justificativa)" required>
        <textarea v-bind="attrs" v-model="justificativa" rows="3" maxlength="250" @input="erros = {}"></textarea>
      </FormField>
      <div class="flex flex-wrap justify-end gap-3">
        <AppButton variant="secondary" @click="vm.abrirEstorno(null)">{{ t('financeiro.cancelar') }}</AppButton>
        <AppButton type="submit" variant="danger" :loading="ocupado" :disabled="!online">{{ t('financeiro.lancamentos.confirmarEstorno') }}</AppButton>
      </div>
    </form>
  </Modal>
</template>

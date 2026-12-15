<script setup lang="ts">
import { nextTick, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { uuidv7 } from '@/shared/helpers/uuid'
import Avisos from '../components/Avisos.vue'
import { estaOnline, financeiroRepo, tradutor } from '../deps'
import { CATEGORIAS, TIPOS_COMPROVANTE } from '../use-cases/financeiro'
import { useLancamentoFormViewModel } from '../viewmodels/useLancamentoForm.viewmodel'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const online = useOnline()
const vm = useLancamentoFormViewModel({
  repo: financeiroRepo,
  tr: tradutor,
  tipo: typeof route.query.tipo === 'string' ? route.query.tipo : undefined,
  agora: () => new Date(),
  online: estaOnline,
  gerarChave: () => uuidv7(),
  aoConcluir: () => router.push('/financeiro/lancamentos'),
})
const { mesAtual, form, fundos, pessoas, carregando, salvando, erro, erros } = vm
onMounted(vm.carregar)

const formulario = useTemplateRef<HTMLFormElement>('formulario')
/** Com erro, o foco vai para o primeiro campo inválido. */
async function enviar() {
  if (await vm.salvar()) return
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
const escolher = (e: Event) => vm.escolherArquivo((e.target as HTMLInputElement).files?.[0] ?? null)
</script>

<template>
  <RouterLink to="/financeiro" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('financeiro.voltar') }}
  </RouterLink>
  <h1 class="mb-4 text-2xl font-extrabold sm:text-3xl">{{ t('financeiro.form.title') }}</h1>
  <Avisos :erro="erro" :online="online" />
  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

  <form v-else ref="formulario" class="flex max-w-xl flex-col gap-4" novalidate @submit.prevent="enviar">
    <Card>
      <div class="flex flex-col gap-4">
        <fieldset>
          <legend class="mb-1.5 text-sm font-semibold">{{ t('financeiro.form.tipo') }}</legend>
          <div class="grid grid-cols-2 gap-3">
            <label
              v-for="tipo in ['ENTRADA', 'SAIDA'] as const"
              :key="tipo"
              class="flex min-h-12 cursor-pointer items-center justify-center gap-2 rounded-lg border font-semibold"
              :class="form.tipo === tipo ? 'border-2 border-brand bg-accent-soft' : 'border-line-strong bg-surface'"
            >
              <input v-model="form.tipo" type="radio" name="tipo" :value="tipo" />
              <AppIcon :name="tipo === 'ENTRADA' ? 'arrowDown' : 'arrowUp'" />
              {{ t(`financeiro.tipos.${tipo}`) }}
            </label>
          </div>
        </fieldset>
        <FormField v-slot="attrs" :label="t('financeiro.form.valor')" :error="erros.valor_centavos && t(erros.valor_centavos)" required>
          <input v-bind="attrs" v-model="form.valorTexto" type="text" inputmode="decimal" autocomplete="off" placeholder="0,00" />
        </FormField>
        <FormField v-slot="attrs" :label="t('financeiro.form.fundo')" :error="erros.fundo_id && t(erros.fundo_id)" required>
          <select v-bind="attrs" v-model="form.fundo_id">
            <option v-for="f in fundos" :key="f.id" :value="f.id">{{ f.nome }}</option>
          </select>
        </FormField>
        <FormField v-slot="attrs" :label="t('financeiro.form.categoria')" :hint="t('financeiro.form.categoriaAjuda')" :error="erros.categoria && t(erros.categoria)" required>
          <input v-bind="attrs" v-model="form.categoria" type="text" list="categorias" maxlength="60" autocomplete="off" />
          <datalist id="categorias">
            <option v-for="categoria in CATEGORIAS[form.tipo]" :key="categoria" :value="categoria"></option>
          </datalist>
        </FormField>
        <FormField v-slot="attrs" :label="t('financeiro.form.descricao')" :hint="t('financeiro.form.descricaoAjuda')" :error="erros.descricao && t(erros.descricao)" required>
          <input v-bind="attrs" v-model="form.descricao" type="text" maxlength="250" autocomplete="off" />
        </FormField>
        <FormField v-if="form.tipo === 'ENTRADA'" v-slot="attrs" :label="t('financeiro.form.contribuinte')">
          <select v-bind="attrs" v-model="form.membro_id">
            <option value="">{{ t('financeiro.form.semContribuinte') }}</option>
            <option v-for="p in pessoas" :key="p.id" :value="p.id">{{ p.nome_completo }}</option>
          </select>
        </FormField>
        <FormField v-slot="attrs" :label="t('financeiro.form.competencia')" :error="erros.competencia && t(erros.competencia)" required>
          <input v-bind="attrs" v-model="form.competencia" type="month" :max="mesAtual" />
        </FormField>
        <FormField v-slot="attrs" :label="t('financeiro.form.comprovante')" :hint="t('financeiro.form.comprovanteAjuda')" :error="erros.comprovante && t(erros.comprovante)">
          <input v-bind="attrs" type="file" :accept="TIPOS_COMPROVANTE.join(',')" @change="escolher" />
        </FormField>
      </div>
    </Card>
    <p class="flex items-start gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink">
      <AppIcon name="info" /> {{ t('financeiro.form.aviso') }}
    </p>
    <div class="sticky bottom-20 z-20 rounded-xl border border-line bg-surface p-3 shadow-lg md:bottom-3">
      <AppButton type="submit" class="min-h-14 w-full text-base" :loading="salvando" :disabled="!online">
        {{ t('financeiro.form.salvar') }}
      </AppButton>
    </div>
  </form>
</template>

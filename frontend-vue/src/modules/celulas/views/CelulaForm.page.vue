<script setup lang="ts">
import { nextTick, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { celulasRepo, tradutor } from '../deps'
import { useCelulaFormViewModel } from '../viewmodels/useCelulaForm.viewmodel'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const celulaId = typeof route.params.id === 'string' && route.params.id ? route.params.id : undefined
const vm = useCelulaFormViewModel({
  repo: celulasRepo,
  tr: tradutor,
  celulaId,
  aoConcluir: (id) => router.push(`/celulas/${id}`),
})
const { form, lideres, carregando, erro, erros, salvando } = vm
onMounted(vm.carregar)
const formulario = useTemplateRef<HTMLFormElement>('formulario')
/** Com erro, o foco vai para o primeiro campo inválido. */
async function enviar() {
  if (await vm.salvar()) return
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}

const DIAS = [0, 1, 2, 3, 4, 5, 6]
</script>

<template>
  <RouterLink to="/celulas" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('celulas.voltar') }}
  </RouterLink>
  <h1 class="mb-4 text-2xl font-extrabold sm:text-3xl">{{ t(celulaId ? 'celulas.form.tituloEditar' : 'celulas.form.tituloNova') }}</h1>
  <p v-if="erro" class="mb-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>

  <Card v-else class="max-w-xl">
    <form class="flex flex-col gap-4" novalidate ref="formulario" @submit.prevent="enviar">
      <FormField v-slot="attrs" :label="t('celulas.form.nome')" :error="erros.nome && t(erros.nome)" required>
        <input v-bind="attrs" v-model="form.nome" type="text" maxlength="80" autocomplete="off" />
      </FormField>
      <FormField v-slot="attrs" :label="t('celulas.form.lider')" :error="erros.lider_id && t(erros.lider_id)" required>
        <select v-bind="attrs" v-model="form.lider_id">
          <option value="" disabled>{{ t('celulas.form.escolha') }}</option>
          <option v-for="p in lideres" :key="p.id" :value="p.id">{{ p.nome_completo }}</option>
        </select>
      </FormField>
      <FormField
        v-slot="attrs"
        :label="t('celulas.form.anfitriao')"
        :hint="t('celulas.form.anfitriaoAjuda')"
        :error="erros.anfitriao_nome && t(erros.anfitriao_nome)"
        required
      >
        <input v-bind="attrs" v-model="form.anfitriao_nome" type="text" maxlength="100" autocomplete="off" />
      </FormField>
      <div class="grid grid-cols-2 gap-3">
        <FormField v-slot="attrs" :label="t('celulas.form.dia')" :error="erros.dia_semana && t(erros.dia_semana)" required>
          <select v-bind="attrs" v-model.number="form.dia_semana">
            <option v-for="dia in DIAS" :key="dia" :value="dia">{{ t(`celulas.dias.${dia}`) }}</option>
          </select>
        </FormField>
        <FormField v-slot="attrs" :label="t('celulas.form.horario')" :error="erros.horario && t(erros.horario)" required>
          <input v-bind="attrs" v-model="form.horario" type="time" />
        </FormField>
      </div>
      <label v-if="celulaId" class="flex min-h-11 items-center gap-3 font-semibold">
        <input v-model="form.ativa" type="checkbox" class="size-6 accent-brand" />
        {{ t('celulas.form.ativa') }}
      </label>
      <AppButton type="submit" class="min-h-12 text-base" :loading="salvando">{{ t('celulas.form.salvar') }}</AppButton>
    </form>
  </Card>
</template>

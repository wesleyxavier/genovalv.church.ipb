<script setup lang="ts">
import { nextTick, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { ebdDeps, tradutor } from '../deps'
import { useClasseFormViewModel } from '../viewmodels/useClasseForm.viewmodel'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const classeId = typeof route.params.id === 'string' ? route.params.id : undefined
const { form, opcoes, erros, erro, carregando, salvando, carregar, salvar } = useClasseFormViewModel({
  repo: ebdDeps.repo,
  tr: tradutor,
  classeId,
  aoSalvar: (id) => router.push(`/ebd/${id}`),
})
onMounted(carregar)

async function enviar(evento: Event) {
  const formulario = evento.target as HTMLFormElement
  if (await salvar()) return
  await nextTick()
  focarPrimeiroInvalido(formulario)
}
</script>

<template>
  <PageHeader :title="t(classeId ? 'ebd.form.tituloEditar' : 'ebd.form.tituloNova')" />
  <p v-if="erro" class="mb-4 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">{{ t(erro.key, erro.params) }}</p>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else class="max-w-xl">
    <form class="flex flex-col gap-4" novalidate @submit.prevent="enviar">
      <FormField v-slot="attrs" :label="t('ebd.form.nome')" :error="erros.nome && t(erros.nome)" required>
        <input v-bind="attrs" v-model="form.nome" type="text" maxlength="80" autocomplete="off" />
      </FormField>
      <FormField v-slot="attrs" :label="t('ebd.form.faixa')" :hint="t('ebd.form.faixaAjuda')" :error="erros.faixa_etaria && t(erros.faixa_etaria)">
        <input v-bind="attrs" v-model="form.faixa_etaria" type="text" maxlength="40" autocomplete="off" />
      </FormField>
      <FormField v-slot="attrs" :label="t('ebd.form.professor')" :hint="t('ebd.form.professorAjuda')" :error="erros.professor_id && t(erros.professor_id)" required>
        <select v-bind="attrs" v-model="form.professor_id">
          <option value="">{{ t('ebd.form.escolha') }}</option>
          <optgroup :label="t('ebd.form.professores')">
            <option v-for="p in opcoes.professores" :key="p.id" :value="p.id">{{ p.nome_completo }}</option>
          </optgroup>
          <optgroup :label="t('ebd.form.outros')">
            <option v-for="p in opcoes.outros" :key="p.id" :value="p.id">{{ p.nome_completo }}</option>
          </optgroup>
        </select>
      </FormField>
      <label v-if="classeId" class="flex min-h-11 items-center gap-3 font-semibold">
        <input v-model="form.ativa" type="checkbox" class="size-5" />
        {{ t('ebd.form.ativa') }}
      </label>
      <div class="flex flex-wrap justify-end gap-3">
        <AppButton variant="secondary" @click="router.back()">{{ t('ebd.cancelar') }}</AppButton>
        <AppButton type="submit" :loading="salvando">{{ t('ebd.form.salvar') }}</AppButton>
      </div>
    </form>
  </Card>
</template>

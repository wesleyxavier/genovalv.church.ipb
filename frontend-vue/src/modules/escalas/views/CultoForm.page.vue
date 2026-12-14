<script setup lang="ts">
import { nextTick, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { escalasRepo, tradutor } from '../deps'
import { useCultoFormViewModel } from '../viewmodels/useCultoForm.viewmodel'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const cultoId = typeof route.params.id === 'string' && route.params.id ? route.params.id : undefined
const vm = useCultoFormViewModel({
  repo: escalasRepo,
  tr: tradutor,
  cultoId,
  // Culto novo segue direto para a montagem da escala.
  aoConcluir: (id) => router.push(id && !cultoId ? `/escalas/${id}` : '/escalas'),
})
const { form, carregando, excluindo, erro, erros, salvando } = vm
onMounted(vm.carregar)
const formulario = useTemplateRef<HTMLFormElement>('formulario')
/** Com erro, o foco vai para o primeiro campo inválido. */
async function enviar() {
  if (await vm.salvar()) return
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
</script>

<template>
  <RouterLink to="/escalas" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('escalas.voltar') }}
  </RouterLink>
  <h1 class="mb-4 text-2xl font-extrabold sm:text-3xl">{{ t(cultoId ? 'escalas.culto.tituloEditar' : 'escalas.culto.tituloNovo') }}</h1>
  <p v-if="erro" class="mb-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>

  <Card v-else class="max-w-xl">
    <form class="flex flex-col gap-4" novalidate ref="formulario" @submit.prevent="enviar">
      <FormField v-slot="attrs" :label="t('escalas.culto.titulo')" :hint="t('escalas.culto.tituloAjuda')" :error="erros.titulo && t(erros.titulo)" required>
        <input v-bind="attrs" v-model="form.titulo" type="text" maxlength="80" autocomplete="off" />
      </FormField>
      <FormField v-slot="attrs" :label="t('escalas.culto.data')" :error="erros.data_culto && t(erros.data_culto)" required>
        <input v-bind="attrs" v-model="form.data_culto" type="date" />
      </FormField>
      <div class="grid grid-cols-2 gap-3">
        <FormField v-slot="attrs" :label="t('escalas.culto.inicio')" :error="erros.horario_inicio && t(erros.horario_inicio)" required>
          <input v-bind="attrs" v-model="form.horario_inicio" type="time" />
        </FormField>
        <FormField v-slot="attrs" :label="t('escalas.culto.fim')" :error="erros.horario_fim && t(erros.horario_fim)" required>
          <input v-bind="attrs" v-model="form.horario_fim" type="time" />
        </FormField>
      </div>
      <AppButton type="submit" class="min-h-12 text-base" :loading="salvando">{{ t('escalas.culto.salvar') }}</AppButton>
      <AppButton v-if="cultoId" variant="danger" @click="excluindo = true">{{ t('escalas.culto.excluir') }}</AppButton>
    </form>
  </Card>

  <Modal :open="excluindo" :title="t('escalas.culto.excluir')" @close="excluindo = false">
    <p class="text-sm">{{ t('escalas.culto.excluirTexto') }}</p>
    <template #footer>
      <AppButton variant="secondary" @click="excluindo = false">{{ t('escalas.cancelar') }}</AppButton>
      <AppButton variant="danger" @click="vm.excluir">{{ t('escalas.culto.excluir') }}</AppButton>
    </template>
  </Modal>
</template>

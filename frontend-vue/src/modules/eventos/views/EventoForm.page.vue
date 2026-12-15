<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { api } from '@/shared/http/apiClient'
import { createEventosRepository } from '../repository/eventos.repository'
import { useEventoFormViewModel } from '../viewmodels/useEventoForm.viewmodel'

const { t, te } = useI18n()
const route = useRoute()
const router = useRouter()
const id = route.params.id ? String(route.params.id) : undefined
const voltar = id ? `/eventos/${id}` : '/eventos'
const { form, estado, carregando, pronto, salvando, erro, erros, carregar, salvar } = useEventoFormViewModel({
  id,
  repo: createEventosRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
  aoSalvar: (salvo) => router.push(`/eventos/${salvo}`),
})
onMounted(carregar)

const formulario = ref<HTMLFormElement | null>(null)
async function enviar(publicar: boolean) {
  await salvar(publicar)
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
const erroDe = (campo: string) => (erros.value[campo] ? t(erros.value[campo]) : undefined)
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <PageHeader :title="t(id ? 'eventos.form.tituloEditar' : 'eventos.form.tituloNovo')">
      <RouterLink :to="voltar" :aria-label="t('eventos.form.fechar')" class="flex size-11 items-center justify-center rounded-lg hover:bg-accent-soft">
        <AppIcon name="close" />
      </RouterLink>
    </PageHeader>
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

    <Card v-else-if="pronto">
      <form ref="formulario" novalidate class="flex flex-col gap-4" @submit.prevent="enviar(estado === 'RASCUNHO')">
        <FormField v-slot="attrs" :label="t('eventos.form.titulo')" :error="erroDe('titulo')" required>
          <input v-bind="attrs" v-model="form.titulo" type="text" maxlength="120" />
        </FormField>
        <div class="grid gap-4 sm:grid-cols-2">
          <FormField v-slot="attrs" :label="t('eventos.form.dataInicio')" :error="erroDe('data_inicio')" required>
            <input v-bind="attrs" v-model="form.data_inicio" type="date" />
          </FormField>
          <FormField v-slot="attrs" :label="t('eventos.form.horaInicio')" :error="erroDe('hora_inicio')" required>
            <input v-bind="attrs" v-model="form.hora_inicio" type="time" />
          </FormField>
          <FormField v-slot="attrs" :label="t('eventos.form.dataFim')" :hint="t('eventos.form.dataFimAjuda')">
            <input v-bind="attrs" v-model="form.data_fim" type="date" />
          </FormField>
          <FormField v-slot="attrs" :label="t('eventos.form.horaFim')" :error="erroDe('hora_fim')" required>
            <input v-bind="attrs" v-model="form.hora_fim" type="time" />
          </FormField>
        </div>
        <FormField v-slot="attrs" :label="t('eventos.form.local')" :error="erroDe('local')">
          <input v-bind="attrs" v-model="form.local" type="text" maxlength="120" />
        </FormField>
        <FormField v-slot="attrs" :label="t('eventos.form.responsavel')" :error="erroDe('responsavel')">
          <input v-bind="attrs" v-model="form.responsavel" type="text" maxlength="120" />
        </FormField>
        <FormField v-slot="attrs" :label="t('eventos.form.descricao')" :error="erroDe('descricao')">
          <textarea v-bind="attrs" v-model="form.descricao" rows="4" maxlength="2000" />
        </FormField>
        <div class="flex flex-wrap justify-end gap-3">
          <LinkBotao :to="voltar" variant="secondary">{{ t('eventos.form.cancelar') }}</LinkBotao>
          <AppButton v-if="estado === 'RASCUNHO'" variant="secondary" :loading="salvando" @click="enviar(false)">
            {{ t('eventos.form.rascunho') }}
          </AppButton>
          <AppButton type="submit" :loading="salvando">
            {{ t(estado === 'RASCUNHO' ? 'eventos.form.publicar' : 'eventos.form.salvar') }}
          </AppButton>
        </div>
      </form>
    </Card>
  </div>
</template>

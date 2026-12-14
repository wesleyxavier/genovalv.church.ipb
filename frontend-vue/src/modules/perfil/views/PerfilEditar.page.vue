<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import { formatarTelefone } from '@/modules/membros/use-cases/membros'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { api } from '@/shared/http/apiClient'
import { createPerfilRepository } from '../repository/perfil.repository'
import { useEditarPerfilViewModel } from '../viewmodels/useEditarPerfil.viewmodel'

const { t, te } = useI18n()
const router = useRouter()
const { form, email, carregando, pronto, salvando, erro, erros, carregar, salvar } = useEditarPerfilViewModel({
  repo: createPerfilRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
  formatarTelefone,
  aoSalvar: () => router.push('/perfil'),
})
onMounted(carregar)

const formulario = ref<HTMLFormElement | null>(null)
async function enviar() {
  await salvar()
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
const erroDe = (campo: string) => (erros.value[campo] ? t(erros.value[campo]) : undefined)
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <RouterLink to="/perfil" class="mb-2 inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong">
      <span aria-hidden="true">←</span> {{ t('perfil.voltar') }}
    </RouterLink>
    <PageHeader :title="t('perfil.editar.title')" />
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

    <Card v-else-if="pronto">
      <form ref="formulario" novalidate class="flex flex-col gap-4" @submit.prevent="enviar">
        <FormField v-slot="attrs" :label="t('perfil.editar.nome')" :error="erroDe('nome_completo')" required>
          <input v-bind="attrs" v-model="form.nome_completo" type="text" maxlength="120" autocomplete="name" />
        </FormField>
        <FormField v-slot="attrs" :label="t('perfil.email')" :hint="t('perfil.editar.emailAjuda')">
          <input v-bind="attrs" :value="email" type="email" readonly />
        </FormField>
        <FormField v-slot="attrs" :label="t('perfil.telefone')" :error="erroDe('telefone')" :hint="t('perfil.editar.telefoneAjuda')">
          <input v-bind="attrs" v-model="form.telefone" type="tel" maxlength="20" autocomplete="tel" />
        </FormField>
        <FormField v-slot="attrs" :label="t('perfil.editar.dataNascimento')" :error="erroDe('data_nascimento')">
          <input v-bind="attrs" v-model="form.data_nascimento" type="date" autocomplete="bday" />
        </FormField>
        <div class="flex flex-wrap justify-end gap-3">
          <LinkBotao to="/perfil" variant="secondary">{{ t('perfil.editar.cancelar') }}</LinkBotao>
          <AppButton type="submit" :loading="salvando">{{ t('perfil.editar.salvar') }}</AppButton>
        </div>
      </form>
    </Card>
  </div>
</template>

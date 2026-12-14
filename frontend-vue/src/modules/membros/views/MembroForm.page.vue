<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import ErroMensagem from '../components/ErroMensagem.vue'
import LinkBotao from '../components/LinkBotao.vue'
import { createMembrosRepository } from '../repository/membros.repository'
import { VINCULOS } from '../use-cases/membros'
import { useMembroFormViewModel } from '../viewmodels/useMembroForm.viewmodel'

const PERFIS = ['Admin', 'Secretaria', 'Tesouraria', 'ProfessorEBD', 'LiderCelula', 'LiderMinisterio', 'Membro']

const { t, te } = useI18n()
const router = useRouter()
const parametro = useRoute().params.id
const id = parametro ? String(parametro) : undefined
const { form, novo, admin, carregando, salvando, erro, campos, carregar, salvar } = useMembroFormViewModel({
  repo: createMembrosRepository(api),
  session,
  tr: { t: (key, params) => t(key, params ?? {}), te },
  id,
  aoSalvar: (salvo) => router.push(`/membros/${salvo}`),
})
onMounted(carregar)

const formulario = ref<HTMLFormElement | null>(null)
async function enviar() {
  await salvar()
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
const erroDe = (campo: string) => (campos.value[campo] ? t(campos.value[campo]) : undefined)
</script>

<template>
  <PageHeader :title="novo ? t('membros.form.tituloNovo') : t('membros.form.tituloEditar')">
    <RouterLink
      :to="id ? `/membros/${id}` : '/membros'"
      :aria-label="t('membros.form.fechar')"
      class="flex size-11 items-center justify-center rounded-lg text-ink hover:bg-accent-soft"
    >
      <AppIcon name="close" />
    </RouterLink>
  </PageHeader>
  <ErroMensagem :erro="erro" />
  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

  <form v-else ref="formulario" novalidate class="flex flex-col gap-4" @submit.prevent="enviar">
    <Card :title="t('membros.form.identificacao')" icon="user">
      <div class="grid gap-4 sm:grid-cols-2">
        <FormField v-slot="attrs" class="sm:col-span-2" :label="t('membros.campos.nomeCompleto')" :error="erroDe('nome_completo')" required>
          <input v-bind="attrs" v-model="form.nome_completo" type="text" maxlength="120" autocomplete="off" />
        </FormField>
        <FormField v-slot="attrs" :label="t('membros.campos.nomeExibicao')" :error="erroDe('nome_exibicao')" required>
          <input v-bind="attrs" v-model="form.nome_exibicao" type="text" maxlength="60" autocomplete="off" />
        </FormField>
        <FormField v-slot="attrs" :label="t('membros.campos.cpf')" :error="erroDe('cpf')" :hint="t('membros.form.dicaCpf')">
          <input v-bind="attrs" v-model="form.cpf" type="text" inputmode="numeric" maxlength="14" autocomplete="off" />
        </FormField>
        <FormField v-slot="attrs" :label="t('membros.campos.vinculo')" :error="erroDe('vinculo')">
          <select v-bind="attrs" v-model="form.vinculo">
            <option v-for="vinculo in VINCULOS" :key="vinculo" :value="vinculo">{{ t(`membros.vinculos.${vinculo}`) }}</option>
          </select>
        </FormField>
        <FormField v-if="admin" v-slot="attrs" :label="t('membros.campos.perfil')" :error="erroDe('perfil')">
          <select v-bind="attrs" v-model="form.perfil">
            <option v-for="perfil in PERFIS" :key="perfil" :value="perfil">{{ t(`common.perfis.${perfil}`) }}</option>
          </select>
        </FormField>
        <FormField v-slot="attrs" :label="t('membros.campos.dataNascimento')" :error="erroDe('data_nascimento')">
          <input v-bind="attrs" v-model="form.data_nascimento" type="date" />
        </FormField>
        <FormField v-slot="attrs" :label="t('membros.campos.dataBatismo')" :error="erroDe('data_batismo')">
          <input v-bind="attrs" v-model="form.data_batismo" type="date" />
        </FormField>
      </div>
    </Card>

    <Card :title="t('membros.form.contato')" icon="info">
      <div class="grid gap-4 sm:grid-cols-2">
        <FormField v-slot="attrs" :label="t('membros.campos.email')" :error="erroDe('email')">
          <input v-bind="attrs" v-model="form.email" type="email" maxlength="120" autocomplete="off" />
        </FormField>
        <FormField v-slot="attrs" :label="t('membros.campos.telefone')" :error="erroDe('telefone')" :hint="t('membros.form.dicaTelefone')">
          <input v-bind="attrs" v-model="form.telefone" type="tel" maxlength="20" autocomplete="off" />
        </FormField>
      </div>
    </Card>

    <Card v-if="novo" tone="warning">
      <p class="mb-2 text-sm text-ink">{{ t('membros.form.termo') }}</p>
      <label class="flex min-h-11 cursor-pointer items-center gap-3 font-semibold">
        <input
          v-model="form.consentimento"
          type="checkbox"
          class="size-5 shrink-0 accent-brand"
          aria-required="true"
          :aria-invalid="campos.consentimento ? true : undefined"
          :aria-describedby="campos.consentimento ? 'erro-consentimento' : undefined"
        />
        {{ t('membros.form.consentimento') }}
      </label>
      <p v-if="campos.consentimento" id="erro-consentimento" class="flex items-center gap-1.5 text-sm font-medium text-danger">
        <AppIcon name="alert" :size="16" />
        {{ erroDe('consentimento') }}
      </p>
    </Card>

    <div class="flex flex-wrap justify-end gap-3">
      <LinkBotao :to="id ? `/membros/${id}` : '/membros'" variant="secondary">{{ t('membros.form.cancelar') }}</LinkBotao>
      <AppButton type="submit" :loading="salvando">{{ t('membros.form.salvar') }}</AppButton>
    </div>
  </form>
</template>

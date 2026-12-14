<script setup lang="ts">
import { nextTick, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { escalasRepo, tradutor } from '../deps'
import { useMinisteriosViewModel } from '../viewmodels/useMinisterios.viewmodel'

const { t } = useI18n()
const vm = useMinisteriosViewModel({ repo: escalasRepo, tr: tradutor })
const { ministerios, pessoas, form, carregando, ocupado, erro, erros } = vm
onMounted(vm.carregar)
const formulario = useTemplateRef<HTMLFormElement>('formulario')
/** Com erro, o foco vai para o primeiro campo inválido. */
async function enviar() {
  if (await vm.adicionar()) return
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}

const PAPEIS = [
  { papel: 'lideres', titulo: 'escalas.ministerios.lideres' },
  { papel: 'membros', titulo: 'escalas.ministerios.equipe' },
] as const
</script>

<template>
  <RouterLink to="/escalas" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('escalas.voltar') }}
  </RouterLink>
  <h1 class="text-2xl font-extrabold sm:text-3xl">{{ t('escalas.ministerios.title') }}</h1>
  <p class="mb-4 text-muted">{{ t('escalas.ministerios.intro') }}</p>
  <p v-if="erro" class="mb-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>

  <div v-else class="grid items-start gap-4 lg:grid-cols-2">
    <Card :title="t('escalas.ministerios.adicionar')" icon="users">
      <form class="flex flex-col gap-3" novalidate ref="formulario" @submit.prevent="enviar">
        <FormField v-slot="attrs" :label="t('escalas.montar.ministerio')" :hint="t('escalas.montar.ministerioAjuda')" :error="erros.ministerio && t(erros.ministerio)" required>
          <input v-bind="attrs" v-model="form.ministerio" type="text" list="ministerios" maxlength="50" autocomplete="off" />
          <datalist id="ministerios">
            <option v-for="m in ministerios" :key="m.nome" :value="m.nome" />
          </datalist>
        </FormField>
        <FormField v-slot="attrs" :label="t('escalas.montar.pessoa')" :error="erros.membro_id && t(erros.membro_id)" required>
          <select v-bind="attrs" v-model="form.membro_id">
            <option value="" disabled>{{ t('escalas.montar.escolha') }}</option>
            <option v-for="p in pessoas" :key="p.id" :value="p.id">{{ p.nome_completo }}</option>
          </select>
        </FormField>
        <FormField v-slot="attrs" :label="t('escalas.ministerios.papel')" required>
          <select v-bind="attrs" v-model="form.papel">
            <option value="membros">{{ t('escalas.ministerios.equipe') }}</option>
            <option value="lideres">{{ t('escalas.ministerios.lider') }}</option>
          </select>
        </FormField>
        <AppButton type="submit" class="min-h-12" :loading="ocupado">{{ t('escalas.ministerios.salvar') }}</AppButton>
      </form>
    </Card>

    <div class="flex flex-col gap-4">
      <Card v-if="!ministerios.length">
        <EmptyState icon="group" :title="t('escalas.ministerios.vazio')" />
      </Card>
      <Card v-for="m in ministerios" :key="m.nome" :title="m.nome" icon="group">
        <section v-for="{ papel, titulo } in PAPEIS" :key="papel" class="mb-2">
          <h3 class="text-sm font-bold text-accent-strong">{{ t(titulo) }}</h3>
          <p v-if="!m[papel].length" class="text-sm text-muted">{{ t('escalas.ministerios.ninguem') }}</p>
          <ul v-else>
            <li v-for="pessoa in m[papel]" :key="pessoa.membro_id" class="flex items-center justify-between gap-2 border-b border-line">
              <span class="text-sm">{{ pessoa.nome }}</span>
              <AppButton
                variant="ghost"
                :aria-label="t('escalas.ministerios.removerDe', { nome: pessoa.nome, ministerio: m.nome })"
                @click="vm.remover(m.nome, papel, pessoa)"
              >
                {{ t('escalas.ministerios.remover') }}
              </AppButton>
            </li>
          </ul>
        </section>
      </Card>
    </div>
  </div>
</template>

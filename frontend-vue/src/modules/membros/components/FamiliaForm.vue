<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import { api } from '@/shared/http/apiClient'
import { createMembrosRepository } from '../repository/membros.repository'
import { NOVA_FAMILIA } from '../use-cases/membros'
import { useFamiliaViewModel } from '../viewmodels/useFamilia.viewmodel'
import ErroMensagem from './ErroMensagem.vue'

const props = defineProps<{ id: string; atual: string | null }>()
const emit = defineEmits<{ salva: [] }>()
const { t, te } = useI18n()
const { familias, escolha, nome, erro, erros, salvando, carregar, salvar } = useFamiliaViewModel({
  repo: createMembrosRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
  id: props.id,
  aoSalvar: () => emit('salva'),
})
onMounted(() => carregar(props.atual))
const erroDe = (campo: string) => (erros.value[campo] ? t(erros.value[campo]) : undefined)
</script>

<template>
  <form novalidate class="mt-4 flex flex-col gap-3 border-t border-line pt-4" @submit.prevent="salvar">
    <ErroMensagem :erro="erro" />
    <FormField v-slot="attrs" :label="t('membros.familia.escolha')" :error="erroDe('familia_id')">
      <select v-bind="attrs" v-model="escolha">
        <option value="">{{ t('membros.familia.nenhuma') }}</option>
        <option v-for="familia in familias" :key="familia.id" :value="familia.id">{{ familia.nome }}</option>
        <option :value="NOVA_FAMILIA">{{ t('membros.familia.nova') }}</option>
      </select>
    </FormField>
    <FormField v-if="escolha === NOVA_FAMILIA" v-slot="attrs" :label="t('membros.familia.nome')" :error="erroDe('nova')" required>
      <input v-bind="attrs" v-model="nome" type="text" maxlength="80" autocomplete="off" />
    </FormField>
    <div class="flex justify-end">
      <AppButton type="submit" :loading="salvando">{{ t('membros.familia.salvar') }}</AppButton>
    </div>
  </form>
</template>

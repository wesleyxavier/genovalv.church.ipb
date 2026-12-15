<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { type Tema, TEMAS, useTema } from '@/shared/composables/useTema'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import { createAdministracaoRepository } from '../repository/administracao.repository'
import { createSaudeRepository } from '../repository/saude.repository'
import { useConfiguracoesViewModel } from '../viewmodels/useConfiguracoes.viewmodel'

const { t, te } = useI18n()
const {
  form,
  carregando,
  erro,
  erros,
  salvando,
  podeEditar,
  perfil,
  sessaoAte,
  aparelhoAte,
  sistema,
  verificar,
  carregar,
  salvar,
} = useConfiguracoesViewModel({
  repo: createAdministracaoRepository(api),
  saude: createSaudeRepository(),
  session,
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(() => Promise.all([carregar(), verificar()]))

const { tema, escolher } = useTema()
const tons = { verificando: 'neutral', ok: 'success', falha: 'danger' } as const
const descricoes = { verificando: 'descricaoVerificando', ok: 'descricao', falha: 'descricaoFalha' } as const
const erroDe = (campo: string) => (erros.value[campo] ? t(erros.value[campo]) : undefined)
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <PageHeader :title="t('administracao.configuracoes.title')" />
    <ErroMensagem :erro="erro" />
    <div class="flex flex-col gap-4">
      <Card :title="t('administracao.configuracoes.igreja')" icon="home">
        <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
        <form v-else-if="podeEditar" novalidate class="flex flex-col gap-4" @submit.prevent="salvar">
          <FormField v-slot="attrs" :label="t('administracao.configuracoes.nome')" :error="erroDe('nome')" required>
            <input v-bind="attrs" v-model="form.nome" type="text" maxlength="120" autocomplete="off" />
          </FormField>
          <FormField v-slot="attrs" :label="t('administracao.configuracoes.endereco')" :error="erroDe('endereco')">
            <input v-bind="attrs" v-model="form.endereco" type="text" maxlength="200" autocomplete="off" />
          </FormField>
          <div class="flex justify-end">
            <AppButton type="submit" :loading="salvando">{{ t('administracao.configuracoes.salvar') }}</AppButton>
          </div>
        </form>
        <template v-else>
          <dl class="divide-y divide-line text-sm">
            <div class="py-2">
              <dt class="text-muted">{{ t('administracao.configuracoes.nome') }}</dt>
              <dd class="font-semibold">{{ form.nome || t('administracao.configuracoes.naoInformado') }}</dd>
            </div>
            <div class="py-2">
              <dt class="text-muted">{{ t('administracao.configuracoes.endereco') }}</dt>
              <dd class="font-semibold">{{ form.endereco || t('administracao.configuracoes.naoInformado') }}</dd>
            </div>
          </dl>
          <p class="mt-2 text-sm text-muted">{{ t('administracao.configuracoes.somenteAdmin') }}</p>
        </template>
      </Card>

      <Card :title="t('administracao.configuracoes.aparencia')" icon="contrast">
        <FormField v-slot="attrs" :label="t('administracao.configuracoes.tema')" :hint="t('administracao.configuracoes.temaAjuda')">
          <select v-bind="attrs" :value="tema" @change="escolher(($event.target as HTMLSelectElement).value as Tema)">
            <option v-for="opcao in TEMAS" :key="opcao" :value="opcao">
              {{ t(`administracao.configuracoes.temas.${opcao}`) }}
            </option>
          </select>
        </FormField>
      </Card>

      <Card :title="t('administracao.sessao.title')" icon="clock">
        <dl class="divide-y divide-line text-sm">
          <div class="flex flex-wrap justify-between gap-2 py-2">
            <dt class="text-muted">{{ t('administracao.sessao.perfil') }}</dt>
            <dd class="font-semibold">{{ perfil ? t(`common.perfis.${perfil}`) : '' }}</dd>
          </div>
          <div class="flex flex-wrap justify-between gap-2 py-2">
            <dt class="text-muted">{{ t('administracao.sessao.validaAte') }}</dt>
            <dd class="font-semibold tabular-nums">{{ sessaoAte }}</dd>
          </div>
          <div class="flex flex-wrap justify-between gap-2 py-2">
            <dt class="text-muted">{{ t('administracao.sessao.aparelhoAte') }}</dt>
            <dd class="font-semibold tabular-nums">{{ aparelhoAte }}</dd>
          </div>
        </dl>
        <p class="mt-2 text-sm text-muted">{{ t('administracao.sessao.renovacao') }}</p>
      </Card>

      <Card :title="t('administracao.sistema.title')" icon="shield">
        <div role="status" class="flex flex-col items-start gap-3">
          <StatusTag :tone="tons[sistema]">{{ t(`administracao.sistema.${sistema}`) }}</StatusTag>
          <p class="text-sm text-muted">{{ t(`administracao.sistema.${descricoes[sistema]}`) }}</p>
        </div>
        <AppButton variant="secondary" class="mt-3" :disabled="sistema === 'verificando'" @click="verificar">
          {{ t('administracao.sistema.verificar') }}
        </AppButton>
      </Card>
    </div>
  </div>
</template>

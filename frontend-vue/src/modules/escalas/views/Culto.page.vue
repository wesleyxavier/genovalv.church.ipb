<script setup lang="ts">
import { nextTick, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { formatarDiaData } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import { escalasRepo, tradutor } from '../deps'
import { useCultoViewModel } from '../viewmodels/useCulto.viewmodel'

const { t } = useI18n()
const route = useRoute()
const vm = useCultoViewModel({ repo: escalasRepo, session, tr: tradutor, cultoId: String(route.params.id) })
const {
  culto,
  grupos,
  ministerios,
  form,
  opcoes,
  global,
  semMinisterio,
  carregando,
  ocupado,
  erro,
  erros,
  substituindo,
  substituto,
  opcoesSubstituto,
  removendo,
} = vm
onMounted(vm.carregar)
const formulario = useTemplateRef<HTMLFormElement>('formulario')
/** Com erro, o foco vai para o primeiro campo inválido. */
async function enviar() {
  if (await vm.escalar()) return
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}

const GRUPOS = ['equipe', 'outros'] as const
const valor = (evento: Event) => (evento.target as HTMLInputElement).value
</script>

<template>
  <RouterLink to="/escalas" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('escalas.voltar') }}
  </RouterLink>
  <h1 class="text-2xl font-extrabold sm:text-3xl">{{ t('escalas.montar.title') }}</h1>
  <p v-if="culto" class="mb-4 text-muted">
    {{ culto.titulo }} · {{ formatarDiaData(culto.data_culto) }} ·
    {{ t('escalas.horario', { inicio: culto.horario_inicio, fim: culto.horario_fim }) }}
  </p>

  <p v-if="erro && !substituindo" class="mb-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>

  <div v-else-if="culto" class="grid items-start gap-4 lg:grid-cols-2">
    <Card :title="t('escalas.montar.adicionar')" icon="users">
      <p v-if="semMinisterio" class="text-sm">{{ t('escalas.montar.semMinisterio') }}</p>
      <form v-else class="flex flex-col gap-3" novalidate ref="formulario" @submit.prevent="enviar">
        <FormField
          v-slot="attrs"
          :label="t('escalas.montar.ministerio')"
          :hint="global ? t('escalas.montar.ministerioAjuda') : undefined"
          :error="erros.ministerio && t(erros.ministerio)"
          required
        >
          <template v-if="global">
            <input v-bind="attrs" type="text" list="ministerios" autocomplete="off" :value="form.ministerio" @change="vm.escolherMinisterio(valor($event))" />
            <datalist id="ministerios">
              <option v-for="m in ministerios" :key="m.nome" :value="m.nome" />
            </datalist>
          </template>
          <select v-else v-bind="attrs" :value="form.ministerio" @change="vm.escolherMinisterio(valor($event))">
            <option value="" disabled>{{ t('escalas.montar.escolha') }}</option>
            <option v-for="m in ministerios" :key="m.nome" :value="m.nome">{{ m.nome }}</option>
          </select>
        </FormField>
        <FormField
          v-slot="attrs"
          :label="t('escalas.montar.funcao')"
          :hint="t('escalas.montar.funcaoAjuda')"
          :error="erros.funcao && t(erros.funcao)"
          required
        >
          <input v-bind="attrs" v-model="form.funcao" type="text" maxlength="50" autocomplete="off" />
        </FormField>
        <FormField
          v-slot="attrs"
          :label="t('escalas.montar.pessoa')"
          :hint="opcoes.equipe.length || opcoes.outros.length ? undefined : t('escalas.montar.pessoaAjuda')"
          :error="erros.membro_id && t(erros.membro_id)"
          required
        >
          <select v-bind="attrs" v-model="form.membro_id">
            <option value="" disabled>{{ t('escalas.montar.escolha') }}</option>
            <template v-for="grupo in GRUPOS" :key="grupo">
              <optgroup v-if="opcoes[grupo].length" :label="t(`escalas.montar.${grupo}`)">
                <option v-for="c in opcoes[grupo]" :key="c.membro_id" :value="c.membro_id">
                  {{ c.ocupado ? t('escalas.montar.ocupado', { nome: c.nome, ministerio: c.ocupado }) : c.nome }}
                </option>
              </optgroup>
            </template>
          </select>
        </FormField>
        <AppButton type="submit" class="min-h-12 text-base" :loading="ocupado">{{ t('escalas.montar.salvar') }}</AppButton>
      </form>
    </Card>

    <Card :title="t('escalas.title')" icon="calendar">
      <p v-if="!grupos.length" class="text-sm text-muted">{{ t('escalas.semEscala') }}</p>
      <section v-for="grupo in grupos" :key="grupo.ministerio" class="mb-3">
        <h3 class="border-b border-line pb-1 text-sm font-bold text-accent-strong">{{ grupo.ministerio }}</h3>
        <ul>
          <li v-for="item in grupo.itens" :key="item.id" class="border-b border-line py-2" data-testid="item-escala">
            <div class="flex items-center justify-between gap-2">
              <p class="min-w-0 text-sm"><span class="font-semibold">{{ item.nome }}</span> · {{ item.funcao }}</p>
              <StatusTag :tone="item.confirmado ? 'success' : 'warning'" :icon="item.confirmado ? 'check' : 'clock'">
                {{ t(item.confirmado ? 'escalas.confirmado' : 'escalas.aConfirmar') }}
              </StatusTag>
            </div>
            <div v-if="vm.gere(item.ministerio)" class="mt-1 flex flex-wrap gap-2">
              <AppButton
                variant="secondary"
                :aria-label="t(item.confirmado ? 'escalas.montar.desfazerDe' : 'escalas.montar.confirmarDe', { nome: item.nome })"
                @click="vm.confirmar(item)"
              >
                {{ t(item.confirmado ? 'escalas.montar.desfazer' : 'escalas.montar.confirmar') }}
              </AppButton>
              <AppButton variant="secondary" :aria-label="t('escalas.montar.substituirDe', { nome: item.nome })" @click="vm.abrirSubstituicao(item)">
                {{ t('escalas.montar.substituir') }}
              </AppButton>
              <AppButton variant="ghost" :aria-label="t('escalas.montar.removerDe', { nome: item.nome })" @click="removendo = item">
                {{ t('escalas.montar.remover') }}
              </AppButton>
            </div>
          </li>
        </ul>
      </section>
    </Card>
  </div>

  <Modal :open="Boolean(substituindo)" :title="t('escalas.montar.substituirTitulo')" @close="substituindo = null">
    <template v-if="substituindo">
      <p class="mb-3 text-sm">
        {{ t('escalas.montar.substituirTexto', { nome: substituindo.nome, funcao: substituindo.funcao, ministerio: substituindo.ministerio }) }}
      </p>
      <p v-if="erro" class="mb-3 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">{{ t(erro.key, erro.params) }}</p>
      <FormField v-slot="attrs" :label="t('escalas.montar.substituto')" required>
        <select v-bind="attrs" v-model="substituto">
          <option value="" disabled>{{ t('escalas.montar.escolha') }}</option>
          <template v-for="grupo in GRUPOS" :key="grupo">
            <optgroup v-if="opcoesSubstituto[grupo].length" :label="t(`escalas.montar.${grupo}`)">
              <option v-for="c in opcoesSubstituto[grupo]" :key="c.membro_id" :value="c.membro_id">
                {{ c.ocupado ? t('escalas.montar.ocupado', { nome: c.nome, ministerio: c.ocupado }) : c.nome }}
              </option>
            </optgroup>
          </template>
        </select>
      </FormField>
    </template>
    <template #footer>
      <AppButton variant="secondary" @click="substituindo = null">{{ t('escalas.cancelar') }}</AppButton>
      <AppButton :disabled="!substituto" :loading="ocupado" @click="vm.substituir">{{ t('escalas.montar.substituir') }}</AppButton>
    </template>
  </Modal>

  <Modal :open="Boolean(removendo)" :title="t('escalas.montar.removerTitulo')" @close="removendo = null">
    <p v-if="removendo" class="text-sm">{{ t('escalas.montar.removerTexto', { nome: removendo.nome, funcao: removendo.funcao }) }}</p>
    <template #footer>
      <AppButton variant="secondary" @click="removendo = null">{{ t('escalas.cancelar') }}</AppButton>
      <AppButton variant="danger" @click="vm.remover">{{ t('escalas.montar.remover') }}</AppButton>
    </template>
  </Modal>
</template>

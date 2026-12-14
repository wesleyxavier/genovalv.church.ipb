<script setup lang="ts">
import { nextTick, onMounted, useTemplateRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import Contador from '@/shared/components/molecules/Contador.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import { celulasRepo, tradutor } from '../deps'
import { useReuniaoViewModel } from '../viewmodels/useReuniao.viewmodel'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const celulaId = String(route.params.id)
const vm = useReuniaoViewModel({
  repo: celulasRepo,
  tr: tradutor,
  celulaId,
  dataInicial: typeof route.query.data === 'string' ? route.query.data : undefined,
  agora: () => new Date(),
  aoConcluir: () => router.push(`/celulas/${celulaId}`),
})
const { hoje, celula, form, ofertaTexto, ofertaInvalida, corrigindo, carregando, salvando, erro, erros } = vm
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
  <RouterLink to="/celulas" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('celulas.voltar') }}
  </RouterLink>
  <h1 class="text-2xl font-extrabold sm:text-3xl">{{ t('celulas.reuniao.title') }}</h1>
  <p v-if="celula" class="mb-3 text-muted">{{ celula.nome }} · {{ t(`celulas.dias.${celula.dia_semana}`) }}</p>
  <p v-if="erro" class="mb-3 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else-if="celula && !celula.ativa">
    <p>{{ t('celulas.reuniao.inativa') }}</p>
  </Card>

  <form v-else-if="celula" class="flex max-w-xl flex-col gap-4" novalidate ref="formulario" @submit.prevent="enviar">
    <p v-if="corrigindo" class="flex items-center gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink">
      <AppIcon name="alert" /> {{ t('celulas.reuniao.jaRegistrada') }}
    </p>
    <Card>
      <div class="flex flex-col gap-4">
        <FormField v-slot="attrs" :label="t('celulas.reuniao.data')" :error="erros.data_reuniao && t(erros.data_reuniao)" required>
          <input v-bind="attrs" type="date" :max="hoje" :value="form.data_reuniao" @change="vm.mudarData(($event.target as HTMLInputElement).value)" />
        </FormField>
        <Contador :label="t('celulas.reuniao.presentes')" :valor="form.presentes_qtd" @alterar="form.presentes_qtd = $event" />
        <Contador :label="t('celulas.reuniao.visitantes')" :valor="form.visitantes_qtd" @alterar="form.visitantes_qtd = $event" />
        <FormField
          v-slot="attrs"
          :label="t('celulas.reuniao.oferta')"
          :hint="t('celulas.reuniao.ofertaAjuda')"
          :error="ofertaInvalida ? t('celulas.reuniao.ofertaInvalida') : undefined"
        >
          <input v-bind="attrs" v-model="ofertaTexto" type="text" inputmode="decimal" autocomplete="off" placeholder="0,00" />
        </FormField>
        <FormField v-slot="attrs" :label="t('celulas.reuniao.pedidos')" :hint="t('celulas.reuniao.pedidosAjuda')">
          <textarea v-bind="attrs" v-model="form.pedidos_oracao" rows="4" maxlength="1000"></textarea>
        </FormField>
      </div>
    </Card>
    <div class="sticky bottom-20 z-20 rounded-xl border border-line bg-surface p-3 shadow-lg md:bottom-3">
      <AppButton type="submit" class="min-h-14 w-full text-base" :loading="salvando">
        {{ t(corrigindo ? 'celulas.reuniao.salvarCorrecao' : 'celulas.reuniao.salvar') }}
      </AppButton>
    </div>
  </form>
</template>

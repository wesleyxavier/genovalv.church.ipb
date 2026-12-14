<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppLogo from '@/shared/components/atoms/AppLogo.vue'
import { formatarDataHora, formatarDiaData } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import { offlineDeps, tradutor } from '../deps'
import { useEscalasViewModel } from '../viewmodels/useEscalas.viewmodel'

const { t } = useI18n()
const vm = useEscalasViewModel({ deps: offlineDeps, session, tr: tradutor })
const { grupos, sincronizadoEm, semPacote, carregando, erro } = vm
onMounted(vm.carregar)

const imprimir = () => window.print()
</script>

<template>
  <div class="no-print mb-4 flex flex-wrap justify-between gap-3">
    <RouterLink to="/escalas" class="inline-flex min-h-11 items-center rounded-lg border border-line-strong bg-surface px-4 text-sm font-semibold">
      {{ t('escalas.voltar') }}
    </RouterLink>
    <AppButton v-if="grupos.length" @click="imprimir">{{ t('escalas.impressao.imprimir') }}</AppButton>
  </div>
  <p v-if="erro" class="mb-4 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">{{ t(erro.key, erro.params) }}</p>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>

  <article v-else class="folha mx-auto max-w-[210mm] rounded-xl border border-line bg-surface p-5 sm:p-8">
    <header class="flex items-center gap-3 border-b-2 border-ink pb-3">
      <span class="rounded-lg bg-brand p-1"><AppLogo :size="36" /></span>
      <div>
        <p class="text-sm font-semibold">{{ t('escalas.impressao.igreja') }}</p>
        <h1 class="text-xl font-extrabold">{{ t('escalas.impressao.title') }}</h1>
        <p v-if="sincronizadoEm" class="text-xs">{{ t('escalas.doAparelho', { quando: formatarDataHora(sincronizadoEm) }) }}</p>
      </div>
    </header>
    <p v-if="semPacote" class="py-4">{{ t('escalas.semPacote') }}</p>
    <p v-else-if="!grupos.length" class="py-4">{{ t('escalas.vazio') }}</p>

    <section v-for="culto in grupos" :key="culto.id" class="mt-4 break-inside-avoid">
      <h2 class="text-sm font-bold">
        {{ culto.titulo }} · {{ formatarDiaData(culto.data_culto) }} ·
        {{ t('escalas.horario', { inicio: culto.horario_inicio, fim: culto.horario_fim }) }}
      </h2>
      <p v-if="!culto.itens.length" class="text-sm">{{ t('escalas.semEscala') }}</p>
      <table v-else class="w-full table-fixed border-collapse text-sm">
        <caption class="sr-only">{{ culto.titulo }}</caption>
        <thead>
          <tr class="border-b-2 border-ink text-left">
            <th scope="col" class="py-1">{{ t('escalas.impressao.ministerio') }}</th>
            <th scope="col" class="py-1">{{ t('escalas.impressao.funcao') }}</th>
            <th scope="col" class="py-1">{{ t('escalas.impressao.pessoa') }}</th>
            <th scope="col" class="w-24 py-1">{{ t('escalas.impressao.situacao') }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="item in culto.itens" :key="item.id" class="border-b border-line-strong align-top">
            <td class="py-1 pr-2 break-words">{{ item.ministerio }}</td>
            <td class="py-1 pr-2 break-words">{{ item.funcao }}</td>
            <td class="py-1 pr-2 break-words">{{ item.nome }}</td>
            <td class="py-1">{{ t(item.confirmado ? 'escalas.confirmado' : 'escalas.aConfirmar') }}</td>
          </tr>
        </tbody>
      </table>
    </section>
  </article>
</template>

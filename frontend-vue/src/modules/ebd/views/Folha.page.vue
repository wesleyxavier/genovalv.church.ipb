<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppLogo from '@/shared/components/atoms/AppLogo.vue'
import { formatarData } from '@/shared/helpers/format'
import { ebdDeps, tradutor } from '../deps'
import { useFolhaViewModel } from '../viewmodels/useFolha.viewmodel'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const { dia, turma, carregando, erro, carregar } = useFolhaViewModel({
  deps: ebdDeps,
  tr: tradutor,
  classeId: String(route.params.id),
  data: typeof route.query.data === 'string' ? route.query.data : undefined,
})
onMounted(carregar)

const imprimir = () => window.print()
const TOTAIS = ['presentes', 'visitantes_qtd', 'biblias_qtd', 'revistas_qtd', 'oferta_centavos']
const VISITANTES = 5
</script>

<template>
  <div class="no-print mb-4 flex flex-wrap justify-between gap-3">
    <AppButton variant="secondary" @click="router.back()">{{ t('ebd.voltar') }}</AppButton>
    <AppButton v-if="turma" @click="imprimir">{{ t('ebd.folha.imprimir') }}</AppButton>
  </div>
  <p v-if="erro" class="mb-4 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">{{ t(erro.key, erro.params) }}</p>
  <h1 v-if="!turma" class="text-2xl font-extrabold">{{ t('ebd.folha.title') }}</h1>
  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>
  <p v-else-if="!turma && !erro">{{ t('ebd.chamada.semPacote') }}</p>

  <article v-if="turma" class="folha mx-auto max-w-[210mm] rounded-xl border border-line bg-surface p-5 sm:p-8">
    <header class="flex items-center gap-3 border-b-2 border-ink pb-3">
      <span class="rounded-lg bg-brand p-1"><AppLogo :size="36" /></span>
      <div>
        <p class="text-sm font-semibold">{{ t('ebd.folha.igreja') }}</p>
        <h1 class="text-xl font-extrabold">{{ t('ebd.folha.title') }}</h1>
      </div>
    </header>
    <dl class="my-3 grid grid-cols-3 gap-2 text-sm">
      <div>
        <dt class="font-semibold">{{ t('ebd.folha.classe') }}</dt>
        <dd>{{ turma.classe.nome }}</dd>
      </div>
      <div>
        <dt class="font-semibold">{{ t('ebd.form.professor') }}</dt>
        <dd>{{ turma.classe.professor_nome }}</dd>
      </div>
      <div>
        <dt class="font-semibold">{{ t('ebd.chamada.data') }}</dt>
        <dd>{{ formatarData(dia) }}</dd>
      </div>
    </dl>

    <table class="w-full border-collapse text-sm">
      <caption class="sr-only">{{ t('ebd.chamada.alunos') }}</caption>
      <thead>
        <tr class="border-b-2 border-ink text-left">
          <th scope="col" class="w-10 py-1">{{ t('ebd.folha.numero') }}</th>
          <th scope="col" class="py-1">{{ t('ebd.folha.aluno') }}</th>
          <th scope="col" class="w-24 py-1 text-center">{{ t('ebd.chamada.presente') }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="(aluno, i) in turma.alunos" :key="aluno.membro_id" class="border-b border-line-strong">
          <td class="py-1.5">{{ i + 1 }}</td>
          <td class="py-1.5">{{ aluno.nome }}</td>
          <td class="py-1.5 text-center"><span class="inline-block size-5 border-2 border-ink align-middle"></span></td>
        </tr>
        <tr v-if="!turma.alunos.length" class="border-b border-line-strong">
          <td colspan="3" class="py-3 text-center">{{ t('ebd.chamada.semAlunos') }}</td>
        </tr>
      </tbody>
    </table>

    <h2 class="mt-5 text-sm font-bold">{{ t('ebd.folha.visitantes') }}</h2>
    <ol class="text-sm">
      <li v-for="n in VISITANTES" :key="n" class="h-8 border-b border-line-strong"></li>
    </ol>

    <div class="mt-5 grid grid-cols-5 gap-3 text-center text-xs font-semibold">
      <div v-for="total in TOTAIS" :key="total">
        <div class="h-12 rounded border-2 border-ink"></div>
        <p class="mt-1">{{ t(`ebd.folha.totais.${total}`) }}</p>
      </div>
    </div>
    <p class="mt-10 w-2/3 border-t border-ink pt-1 text-xs">{{ t('ebd.folha.assinatura') }}</p>
  </article>
</template>

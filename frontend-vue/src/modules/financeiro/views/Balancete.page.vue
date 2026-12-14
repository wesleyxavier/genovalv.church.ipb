<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppLogo from '@/shared/components/atoms/AppLogo.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { formatarCentavos, formatarDataHora } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import Avisos from '../components/Avisos.vue'
import { estaOnline, financeiroRepo, tradutor } from '../deps'
import type { SaldoFundo } from '../repository/financeiro.repository'
import { formatarCompetencia, rotuloCategoria } from '../use-cases/financeiro'
import { useBalanceteViewModel } from '../viewmodels/useBalancete.viewmodel'

const { t } = useI18n()
const route = useRoute()
const online = useOnline()
const vm = useBalanceteViewModel({
  repo: financeiroRepo,
  session,
  tr: tradutor,
  competenciaInicial: typeof route.query.competencia === 'string' ? route.query.competencia : undefined,
  agora: () => new Date(),
  online: estaOnline,
  imprimir: () => window.print(),
})
const { mesAtual, competencia, balancete, fechamentos, carregando, ocupado, erro, confirmando, podeFechar } = vm
onMounted(vm.carregar)

const COLUNAS = ['anterior', 'entradas', 'saidas', 'estornos', 'final'] as const
const linhasDoFundo = (f: SaldoFundo) =>
  [
    ['anterior', f.saldo_anterior_centavos],
    ['entradas', f.entradas_centavos],
    ['saidas', f.saidas_centavos],
    ['estornos', f.estornos_centavos],
    ['final', f.saldo_final_centavos],
  ] as const
</script>

<template>
  <div class="no-print">
    <RouterLink to="/financeiro" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
      <span aria-hidden="true">←</span> {{ t('financeiro.voltar') }}
    </RouterLink>
    <Avisos :erro="erro" :online="online" />
    <div class="mb-4 flex flex-wrap items-end justify-between gap-3">
      <FormField v-slot="attrs" class="w-full sm:w-56" :label="t('financeiro.mes')">
        <input v-bind="attrs" type="month" :max="mesAtual" :value="competencia" @change="vm.mudarMes(($event.target as HTMLInputElement).value)" />
      </FormField>
      <div class="flex w-full flex-wrap gap-3 sm:w-auto">
        <AppButton v-if="balancete" variant="secondary" class="flex-1" @click="vm.imprimir">{{ t('financeiro.balancete.imprimir') }}</AppButton>
        <AppButton v-if="podeFechar" class="flex-1" :loading="ocupado" :disabled="!online" @click="confirmando = true">
          {{ t('financeiro.balancete.fechar') }}
        </AppButton>
      </div>
    </div>
  </div>
  <h1 v-if="!balancete" class="text-2xl font-extrabold">{{ t('financeiro.balancete.title') }}</h1>
  <p v-if="carregando && !balancete" role="status" class="text-muted">{{ t('common.carregando') }}</p>

  <article v-if="balancete" class="folha mx-auto max-w-[210mm] rounded-xl border border-line bg-surface p-4 sm:p-8 print:border-0 print:p-0">
    <header class="flex items-center gap-3 border-b-2 border-ink pb-3">
      <span class="rounded-lg bg-brand p-1"><AppLogo :size="36" /></span>
      <div>
        <p class="text-sm font-semibold">{{ t('financeiro.balancete.igreja') }}</p>
        <h1 class="text-xl font-extrabold">{{ t('financeiro.balancete.de', { mes: formatarCompetencia(balancete.competencia) }) }}</h1>
      </div>
    </header>
    <p class="mt-2 text-sm text-muted" data-testid="situacao">
      {{
        balancete.fechamento
          ? t('financeiro.balancete.fechadoPor', { nome: balancete.fechamento.fechado_por_nome, data: formatarDataHora(balancete.fechamento.fechado_em) })
          : t('financeiro.balancete.emAberto')
      }}
    </p>

    <h2 class="mt-4 mb-2 font-bold">{{ t('financeiro.balancete.fundos') }}</h2>
    <!-- No celular, um bloco por fundo; no computador e no papel, a tabela. -->
    <div class="flex flex-col gap-3 sm:hidden print:hidden" data-testid="fundos-celular">
      <section v-for="f in balancete.fundos" :key="f.fundo_id" class="rounded-lg border border-line p-3 text-sm">
        <h3 class="mb-1 font-bold">{{ f.nome }}</h3>
        <dl>
          <div v-for="[coluna, valor] in linhasDoFundo(f)" :key="coluna" class="flex justify-between gap-3">
            <dt>{{ t(`financeiro.balancete.${coluna}`) }}</dt>
            <dd class="tabular-nums" :class="coluna === 'final' && 'font-bold'">{{ formatarCentavos(valor) }}</dd>
          </div>
        </dl>
      </section>
      <p class="flex justify-between gap-3 border-t-2 border-ink pt-2 font-bold">
        <span>{{ t('financeiro.balancete.final') }} · {{ t('financeiro.balancete.total') }}</span>
        <span class="tabular-nums">{{ formatarCentavos(balancete.saldo_final_centavos) }}</span>
      </p>
    </div>
    <div class="hidden sm:block print:block">
      <table class="w-full border-collapse text-xs">
        <caption class="sr-only">{{ t('financeiro.balancete.fundos') }}</caption>
        <thead>
          <tr class="border-b-2 border-ink">
            <th scope="col" class="py-1.5 pr-2 text-left">{{ t('financeiro.balancete.fundo') }}</th>
            <th v-for="c in COLUNAS" :key="c" scope="col" class="py-1.5 pl-2 text-right">{{ t(`financeiro.balancete.${c}`) }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="f in balancete.fundos" :key="f.fundo_id" class="border-b border-line">
            <th scope="row" class="py-1.5 pr-2 text-left font-semibold">{{ f.nome }}</th>
            <td class="py-1.5 pl-2 text-right tabular-nums">{{ formatarCentavos(f.saldo_anterior_centavos) }}</td>
            <td class="py-1.5 pl-2 text-right tabular-nums">{{ formatarCentavos(f.entradas_centavos) }}</td>
            <td class="py-1.5 pl-2 text-right tabular-nums">{{ formatarCentavos(f.saidas_centavos) }}</td>
            <td class="py-1.5 pl-2 text-right tabular-nums">{{ formatarCentavos(f.estornos_centavos) }}</td>
            <td class="py-1.5 pl-2 text-right font-bold tabular-nums">{{ formatarCentavos(f.saldo_final_centavos) }}</td>
          </tr>
        </tbody>
        <tfoot>
          <tr class="border-t-2 border-ink font-bold">
            <th scope="row" class="py-1.5 pr-2 text-left">{{ t('financeiro.balancete.total') }}</th>
            <td class="py-1.5 pl-2 text-right tabular-nums">{{ formatarCentavos(balancete.saldo_anterior_centavos) }}</td>
            <td class="py-1.5 pl-2" colspan="3"></td>
            <td class="py-1.5 pl-2 text-right tabular-nums" data-testid="saldo-final">{{ formatarCentavos(balancete.saldo_final_centavos) }}</td>
          </tr>
        </tfoot>
      </table>
    </div>

    <h2 class="mt-5 mb-2 font-bold">{{ t('financeiro.balancete.categorias') }}</h2>
    <p v-if="!balancete.categorias.length" class="text-sm text-muted">{{ t('financeiro.balancete.semMovimento') }}</p>
    <table v-else class="w-full border-collapse text-sm">
      <caption class="sr-only">{{ t('financeiro.balancete.categorias') }}</caption>
      <thead>
        <tr class="border-b-2 border-ink text-left">
          <th scope="col" class="py-1.5">{{ t('financeiro.balancete.categoria') }}</th>
          <th scope="col" class="py-1.5">{{ t('financeiro.balancete.tipo') }}</th>
          <th scope="col" class="py-1.5 text-right">{{ t('financeiro.balancete.valor') }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="c in balancete.categorias" :key="`${c.tipo}-${c.categoria}`" class="border-b border-line">
          <td class="py-1.5">{{ rotuloCategoria(c.categoria, tradutor) }}</td>
          <td class="py-1.5">{{ t(`financeiro.tipos.${c.tipo}`) }}</td>
          <td class="py-1.5 text-right tabular-nums">{{ formatarCentavos(c.valor_centavos) }}</td>
        </tr>
      </tbody>
      <tfoot class="font-bold">
        <tr class="border-t-2 border-ink">
          <th scope="row" colspan="2" class="py-1 text-left">{{ t('financeiro.balancete.entradas') }}</th>
          <td class="py-1 text-right tabular-nums">{{ formatarCentavos(balancete.entradas_centavos) }}</td>
        </tr>
        <tr>
          <th scope="row" colspan="2" class="py-1 text-left">{{ t('financeiro.balancete.saidas') }}</th>
          <td class="py-1 text-right tabular-nums">{{ formatarCentavos(balancete.saidas_centavos) }}</td>
        </tr>
      </tfoot>
    </table>

    <h2 class="mt-5 mb-2 font-bold">{{ t('financeiro.missoes.title') }}</h2>
    <dl class="text-sm">
      <div v-for="[chave, valor] in [
          ['compromissos', balancete.missoes.total_compromissos_centavos],
          ['arrecadado', balancete.missoes.arrecadado_centavos],
          ['complemento', balancete.missoes.complemento_caixa_geral_centavos],
          ['saldo', balancete.missoes.saldo_fundo_missoes_centavos],
        ] as const" :key="chave" class="flex justify-between gap-3 border-b border-line py-1.5">
        <dt>{{ t(`financeiro.missoes.${chave}`) }}</dt>
        <dd class="font-semibold tabular-nums">{{ formatarCentavos(valor) }}</dd>
      </div>
    </dl>

    <div class="mt-12 grid grid-cols-2 gap-8 text-center text-xs">
      <p class="border-t border-ink pt-1">{{ t('financeiro.balancete.assinaturaTesouraria') }}</p>
      <p class="border-t border-ink pt-1">{{ t('financeiro.balancete.assinaturaConselho') }}</p>
    </div>
  </article>

  <Card v-if="balancete" class="no-print mx-auto mt-4 max-w-[210mm]" :title="t('financeiro.balancete.historico')" icon="lock">
    <p v-if="!fechamentos.length" class="text-sm text-muted">{{ t('financeiro.balancete.historicoVazio') }}</p>
    <ul v-else>
      <li v-for="f in fechamentos" :key="f.competencia" class="border-b border-line last:border-0">
        <button type="button" class="min-h-11 w-full py-2 text-left hover:bg-accent-soft" @click="vm.mudarMes(f.competencia)">
          <span class="block font-semibold text-accent-strong">{{ formatarCompetencia(f.competencia) }}</span>
          <span class="block text-sm text-muted">
            {{ t('financeiro.balancete.historicoLinha', { entradas: formatarCentavos(f.total_entradas_centavos), saidas: formatarCentavos(f.total_saidas_centavos) }) }}
          </span>
        </button>
      </li>
    </ul>
  </Card>

  <Modal :open="confirmando" :title="t('financeiro.balancete.fecharTitulo', { mes: formatarCompetencia(competencia) })" @close="confirmando = false">
    <p>{{ t('financeiro.balancete.fecharTexto', { mes: formatarCompetencia(competencia) }) }}</p>
    <p v-if="competencia === mesAtual" class="mt-2 font-semibold text-danger">{{ t('financeiro.balancete.fecharMesAtual') }}</p>
    <template #footer>
      <AppButton variant="secondary" @click="confirmando = false">{{ t('financeiro.cancelar') }}</AppButton>
      <AppButton variant="danger" :disabled="!online" @click="vm.fechar">{{ t('financeiro.balancete.confirmarFechamento') }}</AppButton>
    </template>
  </Modal>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { formatarCentavos, formatarData } from '@/shared/helpers/format'
import { session } from '@/shared/session/session'
import Avisos from '../components/Avisos.vue'
import { estaOnline, financeiroRepo, tradutor } from '../deps'
import { useResumoViewModel } from '../viewmodels/useResumo.viewmodel'

const { t } = useI18n()
const online = useOnline()
const vm = useResumoViewModel({ repo: financeiroRepo, session, tr: tradutor, agora: () => new Date(), online: estaOnline })
const { mesAtual, competencia, resumo, ofertas, confirmando, carregando, ocupado, erro, lanca, confirma, veLancamentos } = vm
onMounted(vm.carregar)

/** A lista longa não empurra os saldos para fora da tela. */
const LIMITE_OFERTAS = 5
const todas = ref(false)

const botao = 'inline-flex min-h-12 items-center justify-center gap-2 rounded-lg border px-4 text-sm font-semibold whitespace-nowrap'
const atalho = 'flex min-h-12 items-center justify-between gap-2 rounded-lg border border-line-strong bg-surface px-4 text-sm font-semibold hover:bg-accent-soft'
</script>

<template>
  <PageHeader :title="t('financeiro.title')">
    <div v-if="lanca" class="flex w-full gap-3 sm:w-auto">
      <RouterLink to="/financeiro/novo?tipo=ENTRADA" :class="[botao, 'flex-1 border-brand bg-brand text-on-brand']">
        <span aria-hidden="true">+</span> {{ t('financeiro.resumo.novaEntrada') }}
      </RouterLink>
      <RouterLink to="/financeiro/novo?tipo=SAIDA" :class="[botao, 'flex-1 border-line-strong bg-surface']">
        <span aria-hidden="true">+</span> {{ t('financeiro.resumo.novaSaida') }}
      </RouterLink>
    </div>
  </PageHeader>
  <Avisos :erro="erro" :online="online" />

  <div class="mb-4 flex flex-wrap items-end justify-between gap-3">
    <FormField v-slot="attrs" class="w-full sm:w-56" :label="t('financeiro.mes')">
      <input v-bind="attrs" type="month" :max="mesAtual" :value="competencia" @change="vm.mudarMes(($event.target as HTMLInputElement).value)" />
    </FormField>
    <StatusTag v-if="resumo" :tone="resumo.fechamento ? 'neutral' : 'success'" :icon="resumo.fechamento ? 'lock' : 'check'">
      {{ t(resumo.fechamento ? 'financeiro.fechado' : 'financeiro.aberto') }}
    </StatusTag>
  </div>
  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

  <template v-if="resumo">
    <dl class="grid grid-cols-2 gap-3 lg:grid-cols-3">
      <div class="rounded-xl border border-line bg-accent-soft p-4">
        <dt class="flex items-center gap-2 text-sm font-semibold text-accent-strong"><AppIcon name="arrowDown" /> {{ t('financeiro.resumo.entradas') }}</dt>
        <dd class="mt-1 text-xl font-extrabold tabular-nums sm:text-2xl" data-testid="total-entradas">{{ formatarCentavos(resumo.entradas_centavos) }}</dd>
      </div>
      <div class="rounded-xl border border-line bg-gold-soft p-4">
        <dt class="flex items-center gap-2 text-sm font-semibold text-gold-ink"><AppIcon name="arrowUp" /> {{ t('financeiro.resumo.saidas') }}</dt>
        <dd class="mt-1 text-xl font-extrabold tabular-nums sm:text-2xl" data-testid="total-saidas">{{ formatarCentavos(resumo.saidas_centavos) }}</dd>
      </div>
      <div class="col-span-2 rounded-xl border border-line bg-surface p-4 lg:col-span-1">
        <dt class="flex items-center gap-2 text-sm font-semibold text-muted"><AppIcon name="money" /> {{ t('financeiro.resumo.saldo') }}</dt>
        <dd class="mt-1 text-xl font-extrabold tabular-nums sm:text-2xl" data-testid="saldo-caixa">{{ formatarCentavos(resumo.saldo_final_centavos) }}</dd>
      </div>
    </dl>

    <div class="mt-4 grid items-start gap-4 lg:grid-cols-2">
      <Card v-if="confirma" class="lg:col-span-2" :title="t('financeiro.ofertas.title')" icon="book">
        <p v-if="!ofertas.length" class="text-sm text-muted">{{ t('financeiro.ofertas.vazio') }}</p>
        <ul v-else>
          <li v-for="oferta in todas ? ofertas : ofertas.slice(0, LIMITE_OFERTAS)" :key="oferta.id" class="flex flex-wrap items-center justify-between gap-3 border-b border-line py-2 last:border-0" data-testid="oferta">
            <div>
              <p class="font-semibold">{{ oferta.classe }} · <span class="tabular-nums">{{ formatarCentavos(oferta.valor_centavos) }}</span></p>
              <p class="text-sm text-muted">{{ t('financeiro.ofertas.linha', { data: formatarData(oferta.data_aula) }) }}</p>
            </div>
            <AppButton
              variant="secondary"
              class="w-full sm:w-auto"
              :disabled="!online || ocupado"
              :aria-label="t('financeiro.ofertas.confirmarDe', { classe: oferta.classe, data: formatarData(oferta.data_aula) })"
              @click="confirmando = oferta"
            >
              {{ t('financeiro.ofertas.confirmar') }}
            </AppButton>
          </li>
        </ul>
        <AppButton v-if="!todas && ofertas.length > LIMITE_OFERTAS" variant="ghost" class="mt-2 w-full" @click="todas = true">
          {{ t('financeiro.ofertas.verTodas', { total: ofertas.length }) }}
        </AppButton>
      </Card>

      <Card :title="t('financeiro.resumo.fundos')" icon="money">
        <dl>
          <div v-for="f in resumo.fundos" :key="f.fundo_id" class="flex justify-between gap-3 border-b border-line py-2 last:border-0">
            <dt>{{ f.nome }}</dt>
            <dd class="font-semibold tabular-nums">{{ formatarCentavos(f.saldo_final_centavos) }}</dd>
          </div>
        </dl>
      </Card>

      <Card :title="t('financeiro.missoes.title')" icon="group">
        <dl data-testid="missoes">
          <div v-for="[chave, valor] in [
              ['compromissos', resumo.missoes.total_compromissos_centavos],
              ['arrecadado', resumo.missoes.arrecadado_centavos],
              ['complemento', resumo.missoes.complemento_caixa_geral_centavos],
              ['saldo', resumo.missoes.saldo_fundo_missoes_centavos],
            ] as const" :key="chave" class="flex justify-between gap-3 border-b border-line py-2 last:border-0">
            <dt>{{ t(`financeiro.missoes.${chave}`) }}</dt>
            <dd class="font-semibold tabular-nums">{{ formatarCentavos(valor) }}</dd>
          </div>
        </dl>
      </Card>
    </div>

    <nav class="mt-4 grid gap-3 sm:grid-cols-3" :aria-label="t('financeiro.resumo.atalhos')">
      <RouterLink v-if="veLancamentos" to="/financeiro/lancamentos" :class="atalho">
        {{ t('financeiro.resumo.lancamentos') }} <AppIcon name="chevron" />
      </RouterLink>
      <RouterLink v-if="veLancamentos" to="/financeiro/compromissos" :class="atalho">
        {{ t('financeiro.resumo.compromissos') }} <AppIcon name="chevron" />
      </RouterLink>
      <RouterLink :to="`/financeiro/balancete?competencia=${competencia}`" :class="atalho">
        {{ t('financeiro.resumo.balancete') }} <AppIcon name="chevron" />
      </RouterLink>
    </nav>
  </template>

  <Modal :open="Boolean(confirmando)" :title="t('financeiro.ofertas.titulo')" @close="confirmando = null">
    <p v-if="confirmando">
      {{ t('financeiro.ofertas.texto', { classe: confirmando.classe, data: formatarData(confirmando.data_aula), valor: formatarCentavos(confirmando.valor_centavos) }) }}
    </p>
    <template #footer>
      <AppButton variant="secondary" @click="confirmando = null">{{ t('financeiro.cancelar') }}</AppButton>
      <AppButton :disabled="!online" @click="vm.confirmar">{{ t('financeiro.ofertas.sim') }}</AppButton>
    </template>
  </Modal>
</template>

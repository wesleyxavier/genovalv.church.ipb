<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import Contador from '@/shared/components/molecules/Contador.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import { formatarData } from '@/shared/helpers/format'
import PainelPendencias from '../components/PainelPendencias.vue'
import { ebdDeps, tradutor } from '../deps'
import { CONTADORES } from '../use-cases/chamada'
import { useChamadaViewModel } from '../viewmodels/useChamada.viewmodel'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const classeId = String(route.params.id)
const vm = useChamadaViewModel({
  deps: ebdDeps,
  tr: tradutor,
  classeId,
  dataInicial: typeof route.query.data === 'string' ? route.query.data : undefined,
})
const {
  hoje,
  data,
  classe,
  alunos,
  chamada,
  origem,
  estado,
  alterada,
  carregando,
  salvando,
  semPacote,
  erro,
  avisos,
  ofertaTexto,
  ofertaInvalida,
  ofertaConfirmada,
  presentes,
  presente,
} = vm
onMounted(vm.carregar)
onUnmounted(vm.encerrar)

function escolherData(evento: Event) {
  const nova = (evento.target as HTMLInputElement).value
  vm.mudarData(nova)
  void router.replace({ query: { data: data.value } })
}

const tons = { nova: 'neutral', enviada: 'success', pendente: 'warning', falhou: 'danger' } as const
</script>

<template>
  <RouterLink to="/ebd" class="mb-2 inline-flex min-h-11 items-center gap-1 text-sm font-semibold text-accent-strong">
    <span aria-hidden="true">←</span> {{ t('ebd.voltar') }}
  </RouterLink>
  <h1 class="text-2xl font-extrabold sm:text-3xl">{{ t('ebd.chamada.title') }}</h1>
  <p v-if="classe" class="text-muted">{{ classe.nome }} · {{ formatarData(data) }}</p>

  <div class="my-3 flex flex-wrap items-end justify-between gap-3">
    <label class="flex flex-col gap-1 text-sm font-semibold">
      {{ t('ebd.chamada.data') }}
      <input type="date" class="min-h-11 rounded-lg border border-line-strong bg-surface px-3" :value="data" :max="hoje" @change="escolherData" />
    </label>
    <RouterLink
      v-if="chamada"
      :to="`/ebd/${classeId}/folha?data=${data}`"
      class="inline-flex min-h-11 items-center rounded-lg border border-line-strong bg-surface px-4 text-sm font-semibold"
    >
      {{ t('ebd.chamada.folha') }}
    </RouterLink>
  </div>

  <PainelPendencias @descartado="vm.carregar" />

  <p v-if="origem === 'aparelho' && chamada" class="mb-3 flex items-center gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink">
    <AppIcon name="offline" /> {{ t('ebd.chamada.semRede') }}
  </p>
  <p v-if="erro" class="mb-3 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
    <AppIcon name="alert" /> {{ t(erro.key, erro.params) }}
  </p>
  <p v-for="aviso in avisos" :key="aviso" class="mb-3 flex items-start gap-2 rounded-lg bg-gold-soft p-3 text-sm font-semibold text-gold-ink">
    <AppIcon name="alert" /> {{ t(aviso) }}
  </p>

  <p v-if="carregando" class="text-muted">{{ t('common.carregando') }}</p>
  <Card v-else-if="semPacote">
    <EmptyState icon="offline" :title="t('ebd.chamada.semPacote')">
      <AppButton @click="vm.carregar">{{ t('ebd.chamada.tentarDeNovo') }}</AppButton>
    </EmptyState>
  </Card>

  <form v-else-if="chamada" class="flex flex-col gap-4" novalidate @submit.prevent="vm.salvar">
    <Card>
      <EmptyState v-if="!alunos.length" icon="users" :title="t('ebd.chamada.semAlunos')" />
      <template v-else>
        <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
          <p class="text-sm text-muted">{{ t('ebd.chamada.toque') }}</p>
          <AppButton variant="secondary" @click="vm.marcarTodos">{{ t('ebd.chamada.marcarTodos') }}</AppButton>
        </div>
        <ul class="flex flex-col gap-2" :aria-label="t('ebd.chamada.alunos')">
          <li v-for="aluno in alunos" :key="aluno.membro_id">
            <button
              type="button"
              role="switch"
              :aria-checked="presente(aluno.membro_id)"
              :aria-label="aluno.nome"
              class="flex min-h-16 w-full items-center gap-3 rounded-xl border-2 px-3 py-2 text-left"
              :class="presente(aluno.membro_id) ? 'border-accent bg-accent-soft' : 'border-line bg-surface'"
              @click="vm.alternar(aluno.membro_id)"
            >
              <Avatar :nome="aluno.nome" />
              <span class="min-w-0 flex-1 font-semibold">{{ aluno.nome }}</span>
              <span class="flex flex-col items-center gap-0.5 text-xs font-bold" aria-hidden="true">
                <span
                  class="flex size-9 items-center justify-center rounded-full"
                  :class="presente(aluno.membro_id) ? 'bg-brand text-on-brand' : 'border-2 border-danger text-danger'"
                >
                  <AppIcon :name="presente(aluno.membro_id) ? 'check' : 'close'" :size="22" />
                </span>
                {{ presente(aluno.membro_id) ? t('ebd.chamada.presente') : t('ebd.chamada.ausente') }}
              </span>
            </button>
          </li>
        </ul>
      </template>
    </Card>

    <Card :title="t('ebd.chamada.totais')" icon="book">
      <div class="flex flex-col gap-3">
        <Contador
          v-for="campo in CONTADORES"
          :key="campo"
          :label="t(`ebd.chamada.campos.${campo}`)"
          :valor="chamada[campo].valor"
          @alterar="vm.definir(campo, $event)"
        />
        <div class="flex flex-col gap-1.5">
          <label for="oferta" class="font-semibold">{{ t('ebd.chamada.campos.oferta_centavos') }}</label>
          <input
            id="oferta"
            type="text"
            inputmode="decimal"
            autocomplete="off"
            placeholder="0,00"
            class="min-h-12 w-full rounded-lg border border-line-strong bg-surface px-3 text-lg font-bold aria-[invalid=true]:border-2 aria-[invalid=true]:border-danger read-only:bg-cream"
            :readonly="ofertaConfirmada"
            :value="ofertaTexto"
            :aria-invalid="ofertaInvalida || undefined"
            aria-describedby="oferta-ajuda"
            @input="vm.digitarOferta(($event.target as HTMLInputElement).value)"
          />
          <p id="oferta-ajuda" class="text-sm" :class="ofertaInvalida ? 'font-medium text-danger' : 'text-muted'">
            {{ ofertaInvalida ? t('ebd.chamada.ofertaInvalida') : t(ofertaConfirmada ? 'ebd.chamada.ofertaConfirmada' : 'ebd.chamada.ofertaAjuda') }}
          </p>
        </div>
      </div>
    </Card>

    <div class="sticky bottom-20 z-20 rounded-xl border border-line bg-surface p-3 shadow-lg md:bottom-3">
      <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
        <p class="text-base font-extrabold" data-testid="contagem">
          {{ t('ebd.chamada.contagem', { presentes, total: alunos.length }) }}
        </p>
        <StatusTag v-if="alterada" tone="warning">{{ t('ebd.chamada.naoSalva') }}</StatusTag>
        <StatusTag v-else :tone="tons[estado]" :icon="estado === 'pendente' ? 'clock' : undefined">
          {{ t(`ebd.chamada.estados.${estado}`) }}
        </StatusTag>
      </div>
      <AppButton type="submit" class="min-h-14 w-full text-base" :loading="salvando">{{ t('ebd.chamada.salvar') }}</AppButton>
    </div>
  </form>
</template>

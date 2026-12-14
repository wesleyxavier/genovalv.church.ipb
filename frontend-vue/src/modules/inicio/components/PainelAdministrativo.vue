<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { IconName } from '@/shared/components/atoms/icons'
import Card from '@/shared/components/molecules/Card.vue'
import { session } from '@/shared/session/session'
import type { MenuItem } from '@/shared/types/module'
import type { Aniversariantes, PainelAdministrativo } from '../repository/painel.repository'
import { destinoDaTarefa, nomeDoMes } from '../use-cases/painel'
import ListaAniversariantes from './ListaAniversariantes.vue'

const props = defineProps<{
  painel: PainelAdministrativo
  aniversariantes: Aniversariantes | null
  atalhos: MenuItem[]
}>()
const { t } = useI18n()

const contadores = computed<{ to: string; icon: IconName; valor: number; rotulo: string }[]>(() => [
  { to: '/membros', icon: 'users', valor: props.painel.membros, rotulo: t('inicio.contadores.membros') },
  { to: '/eventos', icon: 'calendar', valor: props.painel.eventos, rotulo: t('inicio.contadores.eventos') },
  { to: '/comunicados', icon: 'megaphone', valor: props.painel.avisos, rotulo: t('inicio.contadores.avisos') },
])
const tarefas = computed(() =>
  props.painel.tarefas.map((tarefa) => ({
    ...tarefa,
    ...destinoDaTarefa(tarefa.tipo, (acao) => session.pode(acao)),
  })),
)
</script>

<template>
  <ul class="mb-5 grid grid-cols-3 gap-2 sm:gap-3">
    <li v-for="contador in contadores" :key="contador.to" class="flex">
      <RouterLink
        :to="contador.to"
        class="flex w-full flex-col items-center gap-1 rounded-xl border border-line bg-surface p-3 text-center shadow-sm hover:border-accent"
      >
        <span class="text-accent"><AppIcon :name="contador.icon" :size="28" /></span>
        <span class="text-2xl font-extrabold text-ink tabular-nums sm:text-3xl">{{ contador.valor }}</span>
        <span class="text-sm text-muted">{{ contador.rotulo }}</span>
      </RouterLink>
    </li>
  </ul>

  <div class="grid items-start gap-4 lg:grid-cols-2">
    <Card :title="t('inicio.tarefas.title')" icon="check">
      <p v-if="!tarefas.length" class="py-3 text-muted">{{ t('inicio.tarefas.vazio') }}</p>
      <ul v-else class="flex flex-col gap-2">
        <li v-for="tarefa in tarefas" :key="tarefa.tipo">
          <RouterLink
            :to="tarefa.to"
            class="flex min-h-14 items-center gap-3 rounded-lg border border-l-4 border-line px-3 py-2 hover:bg-accent-soft"
            :class="tarefa.tom"
          >
            <span class="min-w-0 flex-1">
              <span class="block font-bold text-ink">{{ t(`inicio.tarefas.${tarefa.tipo}.titulo`) }}</span>
              <span class="block text-sm text-muted">
                {{ t(`inicio.tarefas.${tarefa.tipo}.detalhe`, { total: tarefa.total }, tarefa.total) }}
              </span>
            </span>
            <AppIcon name="chevron" />
          </RouterLink>
        </li>
      </ul>
    </Card>

    <Card v-if="aniversariantes" :title="t('inicio.aniversariantes.doMes', { mes: nomeDoMes(aniversariantes.mes) })" icon="gift">
      <p v-if="!aniversariantes.items.length" class="py-3 text-muted">{{ t('inicio.aniversariantes.vazio') }}</p>
      <ListaAniversariantes v-else :itens="aniversariantes.items" />
      <RouterLink
        to="/aniversariantes"
        class="inline-flex min-h-11 items-center gap-1 rounded-lg text-sm font-semibold text-accent-strong underline-offset-4 hover:underline"
      >
        {{ t('inicio.aniversariantes.verTodos') }} <span aria-hidden="true">→</span>
      </RouterLink>
    </Card>
  </div>

  <section aria-labelledby="atalhos-titulo" class="mt-5">
    <h2 id="atalhos-titulo" class="mb-3 text-lg font-bold text-ink">{{ t('inicio.atalhos') }}</h2>
    <ul class="grid grid-cols-2 gap-3 lg:grid-cols-4">
      <li v-for="item in atalhos" :key="item.to" class="flex">
        <RouterLink
          :to="item.to"
          class="flex min-h-12 w-full items-center gap-3 rounded-xl border border-line bg-surface p-3 font-bold text-ink hover:border-accent"
        >
          <span class="text-accent"><AppIcon :name="item.icon" /></span>
          {{ t(item.labelKey) }}
        </RouterLink>
      </li>
    </ul>
  </section>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import type { IconName } from '@/shared/components/atoms/icons'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import { formatarData } from '@/shared/helpers/format'
import type { MenuItem } from '@/shared/types/module'
import type { PainelMembro } from '../repository/painel.repository'
import { contarNovos, outrosModulos, quandoCurto } from '../use-cases/painel'

const props = defineProps<{ painel: PainelMembro; atalhos: MenuItem[] }>()
const { t } = useI18n()

const cartoes = computed<{ to: string; icon: IconName; titulo: string; texto: string }[]>(() => [
  {
    to: '/eventos/inscricoes',
    icon: 'event',
    titulo: t('inicio.cartoes.meusEventos'),
    texto: t('inicio.cartoes.proximos', { total: props.painel.inscricoes }, props.painel.inscricoes),
  },
  {
    to: '/comunicados',
    icon: 'megaphone',
    titulo: t('inicio.cartoes.comunicados'),
    texto: t('inicio.cartoes.novos', { total: contarNovos(props.painel.comunicados) }, contarNovos(props.painel.comunicados)),
  },
  { to: '/perfil', icon: 'user', titulo: t('inicio.cartoes.perfil'), texto: t('inicio.cartoes.meusDados') },
  { to: '/eventos', icon: 'calendar', titulo: t('inicio.cartoes.calendario'), texto: t('inicio.cartoes.agenda') },
])
const outros = computed(() => outrosModulos(props.atalhos))
const verTodos = 'inline-flex min-h-11 items-center gap-1 rounded-lg text-sm font-semibold text-accent-strong underline-offset-4 hover:underline'
</script>

<template>
  <ul class="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
    <li v-for="cartao in cartoes" :key="cartao.to" class="flex">
      <RouterLink
        :to="cartao.to"
        class="flex w-full flex-col items-center gap-2 rounded-xl border border-line bg-surface p-3 text-center shadow-sm transition-colors hover:border-accent sm:flex-row sm:text-left"
      >
        <span class="flex size-12 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent-strong">
          <AppIcon :name="cartao.icon" :size="26" />
        </span>
        <span>
          <span class="block font-bold text-ink">{{ cartao.titulo }}</span>
          <span class="block text-sm text-muted">{{ cartao.texto }}</span>
        </span>
      </RouterLink>
    </li>
  </ul>

  <div class="grid gap-4 lg:grid-cols-2">
    <Card :title="t('inicio.eventos.title')" icon="calendar">
      <p v-if="!painel.eventos.length" class="py-3 text-muted">{{ t('inicio.eventos.vazio') }}</p>
      <ul v-else class="divide-y divide-line">
        <li v-for="evento in painel.eventos" :key="evento.id">
          <RouterLink :to="`/eventos/${evento.id}`" class="flex min-h-14 items-center gap-3 rounded-lg py-2">
            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-gold-soft text-gold-ink">
              <AppIcon name="calendar" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block font-bold text-ink">{{ evento.titulo }}</span>
              <span class="block text-sm text-muted">{{ quandoCurto(evento.inicio) }}</span>
            </span>
            <StatusTag v-if="evento.inscrito" tone="success" icon="check">{{ t('inicio.eventos.inscrito') }}</StatusTag>
          </RouterLink>
        </li>
      </ul>
      <RouterLink to="/eventos" :class="verTodos">
        {{ t('inicio.eventos.verTodos') }} <span aria-hidden="true">→</span>
      </RouterLink>
    </Card>

    <Card :title="t('inicio.avisos.title')" icon="megaphone">
      <p v-if="!painel.comunicados.length" class="py-3 text-muted">{{ t('inicio.avisos.vazio') }}</p>
      <ul v-else class="divide-y divide-line">
        <li v-for="aviso in painel.comunicados" :key="aviso.id">
          <RouterLink :to="`/comunicados/${aviso.id}`" class="flex min-h-14 items-center gap-3 rounded-lg py-2">
            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent-strong">
              <AppIcon name="megaphone" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block font-bold text-ink">{{ aviso.titulo }}</span>
              <span v-if="aviso.data_publicacao" class="block text-sm text-muted">
                {{ t('inicio.avisos.publicado', { data: formatarData(aviso.data_publicacao) }) }}
              </span>
            </span>
            <StatusTag v-if="aviso.novo" tone="warning">{{ t('inicio.avisos.novo') }}</StatusTag>
          </RouterLink>
        </li>
      </ul>
      <RouterLink to="/comunicados" :class="verTodos">
        {{ t('inicio.avisos.verTodos') }} <span aria-hidden="true">→</span>
      </RouterLink>
    </Card>
  </div>

  <section v-if="outros.length" aria-labelledby="outros-titulo" class="mt-5">
    <h2 id="outros-titulo" class="mb-3 text-lg font-bold text-ink">{{ t('inicio.outros') }}</h2>
    <ul class="grid grid-cols-2 gap-3 lg:grid-cols-4">
      <li v-for="item in outros" :key="item.to" class="flex">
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

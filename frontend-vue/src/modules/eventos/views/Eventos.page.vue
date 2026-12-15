<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { dataDeHoje } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import { createEventosRepository } from '../repository/eventos.repository'
import { diaEMes, horaCurta, quando, tituloDoMes, tomDoEstado } from '../use-cases/agenda'
import { useAgendaViewModel } from '../viewmodels/useAgenda.viewmodel'

const { t, te, tm, rt } = useI18n()
const hoje = dataDeHoje(new Date())
const { mes, modo, dia, semanas, visiveis, carregando, gerencia, erro, quantidade, carregar, mudarMes, escolher } =
  useAgendaViewModel({
    repo: createEventosRepository(api),
    session,
    tr: { t: (key, params) => t(key, params ?? {}), te },
    hoje,
  })
onMounted(carregar)

const diasCurtos = computed(() => (tm('eventos.diasCurtos') as string[]).map((d) => rt(d)))
const titulo = computed(() => tituloDoMes(mes.value))
const tituloLista = computed(() =>
  modo.value === 'mes' && dia.value ? t('eventos.doDia', { data: diaEMes(dia.value) }) : t('eventos.doMes', { mes: titulo.value }),
)
const rotulo = (data: string) => {
  const total = quantidade(data)
  return t(total ? 'eventos.diaComEventos' : 'eventos.diaSemEvento', { data: diaEMes(data), total })
}
const classeDoDia = (data: string, noMes: boolean) => [
  dia.value === data ? 'bg-brand text-on-brand font-bold' : noMes ? 'text-ink hover:bg-accent-soft' : 'text-muted hover:bg-accent-soft',
  data === hoje && dia.value !== data ? 'border-2 border-brand font-bold' : '',
]
</script>

<template>
  <div class="mx-auto max-w-3xl">
    <PageHeader :title="t('eventos.title')">
      <div class="flex flex-wrap gap-3">
        <LinkBotao to="/eventos/inscricoes" variant="secondary">{{ t('eventos.minhas') }}</LinkBotao>
        <LinkBotao v-if="gerencia" to="/eventos/novo">
          <span aria-hidden="true">+</span> {{ t('eventos.novoEvento') }}
        </LinkBotao>
      </div>
    </PageHeader>
    <ErroMensagem :erro="erro" />

    <Card class="mb-4 !px-2 sm:!px-5">
      <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-1">
          <button type="button" class="flex size-11 items-center justify-center rounded-lg hover:bg-accent-soft" :aria-label="t('eventos.mesAnterior')" @click="mudarMes(-1)">
            <AppIcon name="chevron" class="rotate-180" />
          </button>
          <h2 class="min-w-36 text-center text-lg font-bold text-ink" aria-live="polite">{{ titulo }}</h2>
          <button type="button" class="flex size-11 items-center justify-center rounded-lg hover:bg-accent-soft" :aria-label="t('eventos.mesSeguinte')" @click="mudarMes(1)">
            <AppIcon name="chevron" />
          </button>
        </div>
        <div role="group" :aria-label="t('eventos.modo')" class="flex rounded-lg border border-line-strong">
          <button
            v-for="opcao in ['mes', 'lista'] as const"
            :key="opcao"
            type="button"
            class="min-h-11 min-w-16 rounded-lg px-3 text-sm font-semibold"
            :class="modo === opcao ? 'bg-brand text-on-brand' : 'text-ink hover:bg-accent-soft'"
            :aria-pressed="modo === opcao"
            @click="modo = opcao"
          >
            {{ t(`eventos.${opcao}`) }}
          </button>
        </div>
      </div>

      <table v-if="modo === 'mes'" class="w-full table-fixed border-collapse text-center text-sm">
        <caption class="sr-only">{{ t('eventos.calendario', { mes: titulo }) }}</caption>
        <thead>
          <tr>
            <th v-for="nome in diasCurtos" :key="nome" scope="col" class="py-2 font-semibold text-muted">{{ nome }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="semana in semanas" :key="semana[0]!.data">
            <td v-for="celula in semana" :key="celula.data" class="p-0">
              <button
                type="button"
                class="flex h-12 w-full min-w-11 flex-col items-center justify-center rounded-lg"
                :class="classeDoDia(celula.data, celula.noMes)"
                :aria-label="rotulo(celula.data)"
                :aria-pressed="dia === celula.data"
                :aria-current="celula.data === hoje ? 'date' : undefined"
                @click="escolher(celula.data)"
              >
                <span>{{ celula.dia }}</span>
                <span aria-hidden="true" class="size-1.5 rounded-full" :class="quantidade(celula.data) ? (dia === celula.data ? 'bg-on-brand' : 'bg-gold') : 'bg-transparent'" />
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </Card>

    <section aria-labelledby="lista-eventos">
      <h2 id="lista-eventos" class="mb-3 text-base font-bold text-ink">{{ tituloLista }}</h2>
      <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
      <p v-else-if="!visiveis.length" class="text-muted">{{ t('eventos.vazio') }}</p>
      <ul v-else class="flex flex-col gap-3">
        <li v-for="evento in visiveis" :key="evento.id">
          <RouterLink
            :to="`/eventos/${evento.id}`"
            class="flex min-h-16 flex-wrap items-center gap-3 rounded-xl border border-line bg-surface p-3 shadow-sm hover:border-accent sm:p-4"
          >
            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent-strong">
              <AppIcon name="event" :size="22" />
            </span>
            <span class="min-w-0 flex-1">
              <span class="block font-bold break-words text-ink">{{ evento.titulo }}</span>
              <span class="block text-sm text-muted">{{ quando(evento) }} – {{ horaCurta(evento.fim) }}</span>
              <span v-if="evento.local" class="block text-sm text-muted">{{ evento.local }}</span>
            </span>
            <StatusTag v-if="evento.inscrito" tone="success">{{ t('eventos.inscritoTag') }}</StatusTag>
            <StatusTag v-if="evento.estado !== 'PUBLICADO'" :tone="tomDoEstado(evento.estado)">
              {{ t(`eventos.estados.${evento.estado}`) }}
            </StatusTag>
          </RouterLink>
        </li>
      </ul>
    </section>
  </div>
</template>

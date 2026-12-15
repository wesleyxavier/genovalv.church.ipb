<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import { createEventosRepository } from '../repository/eventos.repository'
import { dataPorExtenso, diaDe, horario, tomDoEstado } from '../use-cases/agenda'
import { useEventoViewModel } from '../viewmodels/useEvento.viewmodel'

const { t, te } = useI18n()
const route = useRoute()
const {
  evento,
  carregando,
  confirmandoCancelamento,
  gerencia,
  aberto,
  ocupado,
  erro,
  carregar,
  inscrever,
  desinscrever,
  publicar,
  cancelar,
} = useEventoViewModel({
  id: String(route.params.id),
  repo: createEventosRepository(api),
  session,
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(carregar)

const linhas = computed(() => {
  const e = evento.value
  if (!e) return []
  return [
    { icone: 'calendar', rotulo: t('eventos.data'), valor: dataPorExtenso(diaDe(e.inicio)) },
    { icone: 'clock', rotulo: t('eventos.horario'), valor: horario(e) },
    { icone: 'pin', rotulo: t('eventos.local'), valor: e.local },
    { icone: 'user', rotulo: t('eventos.responsavel'), valor: e.responsavel },
    { icone: 'info', rotulo: t('eventos.descricaoCampo'), valor: e.descricao },
    { icone: 'users', rotulo: t('eventos.totalInscritos'), valor: e.total_inscritos?.toString() },
  ].filter((linha) => linha.valor) as { icone: 'calendar' | 'clock' | 'pin' | 'user' | 'info' | 'users'; rotulo: string; valor: string }[]
})
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <RouterLink to="/eventos" class="mb-2 inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong">
      <span aria-hidden="true">←</span> {{ t('eventos.voltar') }}
    </RouterLink>
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

    <template v-else-if="evento">
      <PageHeader :title="evento.titulo">
        <StatusTag :tone="tomDoEstado(evento.estado)">{{ t(`eventos.estados.${evento.estado}`) }}</StatusTag>
      </PageHeader>
      <Card>
        <dl class="flex flex-col gap-4">
          <div v-for="linha in linhas" :key="linha.rotulo">
            <dt class="flex items-center gap-2 text-sm text-muted">
              <AppIcon :name="linha.icone" class="text-accent" />
              {{ linha.rotulo }}
            </dt>
            <dd class="pl-7 font-medium break-words whitespace-pre-line text-ink">{{ linha.valor }}</dd>
          </div>
        </dl>

        <div class="mt-5 flex flex-col gap-2">
          <template v-if="aberto">
            <template v-if="evento.inscrito">
              <p class="text-sm font-semibold text-accent-strong">{{ t('eventos.jaInscrito') }}</p>
              <AppButton variant="secondary" :loading="ocupado" @click="desinscrever">{{ t('eventos.cancelarInscricao') }}</AppButton>
            </template>
            <AppButton v-else :loading="ocupado" @click="inscrever">{{ t('eventos.inscrever') }}</AppButton>
          </template>
          <p v-else class="text-sm text-muted">{{ t('eventos.semInscricao') }}</p>
        </div>

        <div v-if="gerencia && evento.estado !== 'CANCELADO'" class="mt-5 flex flex-wrap justify-end gap-3 border-t border-line pt-4">
          <LinkBotao :to="`/eventos/${evento.id}/editar`" variant="secondary">{{ t('eventos.editarAcao') }}</LinkBotao>
          <AppButton v-if="evento.estado === 'RASCUNHO'" :loading="ocupado" @click="publicar">{{ t('eventos.publicarAcao') }}</AppButton>
          <AppButton v-else variant="danger" :loading="ocupado" @click="confirmandoCancelamento = true">
            {{ t('eventos.cancelarAcao') }}
          </AppButton>
        </div>
      </Card>
    </template>

    <Modal :open="confirmandoCancelamento" :title="t('eventos.confirmarCancelamento')" @close="confirmandoCancelamento = false">
      <p>{{ t('eventos.confirmarCancelamentoTexto') }}</p>
      <template #footer>
        <AppButton variant="secondary" @click="confirmandoCancelamento = false">{{ t('eventos.manter') }}</AppButton>
        <AppButton variant="danger" @click="cancelar">{{ t('eventos.cancelarAcao') }}</AppButton>
      </template>
    </Modal>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { formatarData } from '@/shared/helpers/format'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import { createComunicadosRepository } from '../repository/comunicados.repository'
import { tomDaSituacao } from '../use-cases/comunicados'
import { useComunicadoViewModel } from '../viewmodels/useComunicado.viewmodel'

const { t, te } = useI18n()
const route = useRoute()
const { comunicado, carregando, confirmandoRetirada, gerencia, ocupado, erro, carregar, publicar, retirar } =
  useComunicadoViewModel({
    id: String(route.params.id),
    repo: createComunicadosRepository(api),
    session,
    tr: { t: (key, params) => t(key, params ?? {}), te },
  })
onMounted(carregar)
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <RouterLink to="/comunicados" class="mb-2 inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong">
      <span aria-hidden="true">←</span> {{ t('comunicados.voltar') }}
    </RouterLink>
    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>

    <template v-else-if="comunicado">
      <PageHeader :title="comunicado.titulo">
        <StatusTag v-if="gerencia" :tone="tomDaSituacao(comunicado.situacao)">
          {{ t(`comunicados.situacoes.${comunicado.situacao}`) }}
        </StatusTag>
      </PageHeader>
      <Card>
        <img
          v-if="comunicado.imagem_url"
          :src="comunicado.imagem_url"
          :alt="t('comunicados.imagemDe', { titulo: comunicado.titulo })"
          class="mb-4 max-h-96 w-full rounded-lg object-cover"
        />
        <!-- Interpolação: HTML no conteúdo aparece como texto e não é executado. -->
        <p class="break-words whitespace-pre-line text-ink">{{ comunicado.conteudo }}</p>
        <p class="mt-4 text-sm text-muted">
          {{ comunicado.data_publicacao ? t('comunicados.publicadoEm', { data: formatarData(comunicado.data_publicacao) }) : t('comunicados.semData') }}
          <template v-if="comunicado.validade"> · {{ t('comunicados.validoAte', { data: formatarData(comunicado.validade) }) }}</template>
        </p>
        <div class="mt-4 flex flex-wrap justify-end gap-3">
          <template v-if="gerencia">
            <LinkBotao :to="`/comunicados/${comunicado.id}/editar`" variant="secondary">{{ t('comunicados.editarAcao') }}</LinkBotao>
            <AppButton
              v-if="comunicado.situacao === 'RASCUNHO' || comunicado.situacao === 'RETIRADO'"
              :loading="ocupado"
              @click="publicar"
            >
              {{ t('comunicados.publicarAcao') }}
            </AppButton>
            <AppButton v-else variant="danger" :loading="ocupado" @click="confirmandoRetirada = true">
              {{ t('comunicados.retirarAcao') }}
            </AppButton>
          </template>
          <LinkBotao to="/comunicados">{{ t('comunicados.voltar') }}</LinkBotao>
        </div>
      </Card>
    </template>

    <Modal :open="confirmandoRetirada" :title="t('comunicados.confirmarRetirada')" @close="confirmandoRetirada = false">
      <p>{{ t('comunicados.confirmarRetiradaTexto') }}</p>
      <template #footer>
        <AppButton variant="secondary" @click="confirmandoRetirada = false">{{ t('comunicados.manter') }}</AppButton>
        <AppButton variant="danger" @click="retirar">{{ t('comunicados.retirarAcao') }}</AppButton>
      </template>
    </Modal>
  </div>
</template>

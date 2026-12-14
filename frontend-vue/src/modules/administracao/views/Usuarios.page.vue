<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import FormField from '@/shared/components/molecules/FormField.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Pagination from '@/shared/components/molecules/Pagination.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import { createAdministracaoRepository } from '../repository/administracao.repository'
import { PERFIS } from '../use-cases/administracao'
import { useUsuariosViewModel } from '../viewmodels/useUsuarios.viewmodel'

const { t, te } = useI18n()
const vm = useUsuariosViewModel({
  repo: createAdministracaoRepository(api),
  session,
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
const {
  filtro,
  itens,
  total,
  pagina,
  tamanho,
  carregando,
  erro,
  selecionado,
  perfilEscolhido,
  convite,
  erroDaAcao,
  ocupado,
  proprio,
  carregar,
  buscar,
} = vm
onMounted(() => carregar())
</script>

<template>
  <div class="mx-auto max-w-3xl">
    <PageHeader :title="t('administracao.usuarios.title')" />

    <form role="search" class="mb-4 grid gap-3 sm:grid-cols-[1fr_14rem_auto] sm:items-end" @submit.prevent="buscar">
      <FormField v-slot="attrs" :label="t('administracao.usuarios.busca')">
        <input v-bind="attrs" v-model="filtro.q" type="search" maxlength="120" autocomplete="off" />
      </FormField>
      <FormField v-slot="attrs" :label="t('administracao.usuarios.perfil')">
        <select v-bind="attrs" v-model="filtro.perfil" @change="buscar">
          <option value="">{{ t('administracao.usuarios.todos') }}</option>
          <option v-for="perfil in PERFIS" :key="perfil" :value="perfil">{{ t(`common.perfis.${perfil}`) }}</option>
        </select>
      </FormField>
      <AppButton type="submit" variant="secondary">{{ t('administracao.usuarios.buscar') }}</AppButton>
    </form>

    <ErroMensagem :erro="erro" />
    <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
    <Card v-else-if="!erro">
      <EmptyState v-if="!itens.length" icon="shield" :title="t('administracao.usuarios.vazio')" />
      <ul v-else :aria-label="t('administracao.usuarios.lista')" class="divide-y divide-line">
        <li v-for="usuario in itens" :key="usuario.id" class="flex flex-wrap items-center gap-3 py-3">
          <Avatar :nome="usuario.nome" />
          <div class="min-w-0 flex-1 basis-40">
            <p class="font-bold text-ink">{{ usuario.nome }}</p>
            <p class="text-sm break-all text-muted">{{ usuario.email ?? t('administracao.usuarios.semEmail') }}</p>
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <StatusTag tone="success">{{ t(`common.perfis.${usuario.perfil}`) }}</StatusTag>
            <StatusTag v-if="usuario.bloqueado" tone="danger" icon="lock">{{ t('administracao.usuarios.bloqueado') }}</StatusTag>
            <StatusTag v-else-if="usuario.convite_pendente" tone="warning" icon="mail">
              {{ t('administracao.usuarios.convitePendente') }}
            </StatusTag>
            <AppButton
              variant="secondary"
              :aria-label="t('administracao.usuarios.gerenciarNome', { nome: usuario.nome })"
              @click="vm.abrir(usuario)"
            >
              {{ t('administracao.usuarios.gerenciar') }}
            </AppButton>
          </div>
        </li>
      </ul>
    </Card>
    <Pagination v-if="total > tamanho" :page="pagina" :page-size="tamanho" :total="total" @update:page="carregar" />

    <Modal :open="selecionado !== null" :title="selecionado?.nome ?? ''" @close="vm.fechar">
      <template v-if="selecionado">
        <p class="mb-3 text-sm text-muted">
          {{ t('administracao.usuarios.sessoes', { total: selecionado.sessoes }, selecionado.sessoes) }}
        </p>
        <ErroMensagem :erro="erroDaAcao" />
        <p v-if="proprio(selecionado.id)" class="rounded-lg bg-gold-soft p-3 text-sm text-gold-ink">
          {{ t('administracao.usuarios.proprio') }}
        </p>
        <template v-else>
          <form class="flex flex-wrap items-end gap-3" @submit.prevent="vm.salvarPerfil">
            <FormField v-slot="attrs" :label="t('administracao.usuarios.perfil')" class="min-w-0 flex-1">
              <select v-bind="attrs" v-model="perfilEscolhido">
                <option v-for="perfil in PERFIS" :key="perfil" :value="perfil">{{ t(`common.perfis.${perfil}`) }}</option>
              </select>
            </FormField>
            <AppButton type="submit" :loading="ocupado">{{ t('administracao.usuarios.salvarPerfil') }}</AppButton>
          </form>

          <div class="mt-4 flex flex-wrap gap-3 border-t border-line pt-4">
            <AppButton v-if="!selecionado.bloqueado" variant="secondary" :loading="ocupado" @click="vm.convidar">
              {{ t('administracao.usuarios.convidar') }}
            </AppButton>
            <AppButton variant="secondary" :loading="ocupado" @click="vm.revogar">
              {{ t('administracao.usuarios.revogar') }}
            </AppButton>
            <AppButton v-if="selecionado.bloqueado" variant="secondary" :loading="ocupado" @click="vm.desbloquear">
              {{ t('administracao.usuarios.desbloquear') }}
            </AppButton>
            <AppButton v-else variant="danger" :loading="ocupado" @click="vm.bloquear">
              {{ t('administracao.usuarios.bloquear') }}
            </AppButton>
          </div>
          <p class="mt-2 text-sm text-muted">{{ t('administracao.usuarios.avisoBloqueio') }}</p>

          <div v-if="convite" role="status" class="mt-3 rounded-lg bg-accent-soft p-3 text-sm">
            <p>{{ t('administracao.usuarios.conviteCriado') }}</p>
            <template v-if="convite.link_simulado">
              <p>{{ t('administracao.usuarios.conviteSimulado') }}</p>
              <RouterLink
                :to="convite.link_simulado"
                class="inline-flex min-h-11 items-center rounded-lg font-semibold text-accent-strong underline underline-offset-4"
              >
                {{ t('administracao.usuarios.abrirConvite') }}
              </RouterLink>
            </template>
          </div>
        </template>
      </template>
    </Modal>
  </div>
</template>

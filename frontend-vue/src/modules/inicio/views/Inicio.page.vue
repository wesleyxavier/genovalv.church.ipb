<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { registry } from '@/app/module-registry'
import ErroMensagem from '@/modules/membros/components/ErroMensagem.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { api } from '@/shared/http/apiClient'
import { session } from '@/shared/session/session'
import PainelAdministrativo from '../components/PainelAdministrativo.vue'
import PainelMembro from '../components/PainelMembro.vue'
import { createPainelRepository } from '../repository/painel.repository'
import { usePainelViewModel } from '../viewmodels/usePainel.viewmodel'

const { t, te } = useI18n()
const { nome, perfil, atalhos, membro, gestao, aniversariantes, carregando, erro, carregar } = usePainelViewModel({
  session,
  menu: registry.menu,
  repo: createPainelRepository(api),
  tr: { t: (key, params) => t(key, params ?? {}), te },
})
onMounted(carregar)
</script>

<template>
  <PageHeader :title="t('inicio.saudacao', { nome })" :subtitle="t('inicio.boasVindas')">
    <StatusTag v-if="perfil" icon="user">{{ t(`common.perfis.${perfil}`) }}</StatusTag>
  </PageHeader>

  <ErroMensagem :erro="erro" />
  <p v-if="carregando" role="status" class="text-muted">{{ t('common.carregando') }}</p>
  <PainelAdministrativo v-else-if="gestao" :painel="gestao" :aniversariantes="aniversariantes" :atalhos="atalhos" />
  <PainelMembro v-else-if="membro" :painel="membro" :atalhos="atalhos" />

  <figure class="mt-6 rounded-xl border-l-4 border-gold bg-gold-soft px-5 py-4 text-center">
    <blockquote class="font-serif text-lg text-ink italic">“{{ t('inicio.versiculo') }}”</blockquote>
    <figcaption class="mt-1 text-sm text-gold-ink">{{ t('inicio.referencia') }}</figcaption>
  </figure>
</template>

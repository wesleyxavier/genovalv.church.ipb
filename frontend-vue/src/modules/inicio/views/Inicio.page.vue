<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { registry } from '@/app/module-registry'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import StatusTag from '@/shared/components/atoms/StatusTag.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import { session } from '@/shared/session/session'
import { createSaudeRepository } from '../repository/saude.repository'
import { useInicioViewModel } from '../viewmodels/useInicio.viewmodel'

const { t } = useI18n()
const { nome, perfil, atalhos, sessaoAte, aparelhoAte, sistema, verificar } = useInicioViewModel({
  session,
  menu: registry.menu,
  saude: createSaudeRepository(),
})
onMounted(verificar)

const cores = ['bg-accent-soft text-accent-strong', 'bg-gold-soft text-gold-ink']
const tons = { verificando: 'neutral', ok: 'success', falha: 'danger' } as const
const descricoes = { verificando: 'descricaoVerificando', ok: 'descricao', falha: 'descricaoFalha' } as const
</script>

<template>
  <PageHeader :title="t('inicio.saudacao', { nome })" :subtitle="t('inicio.boasVindas')">
    <StatusTag v-if="perfil" icon="user">{{ t(`common.perfis.${perfil}`) }}</StatusTag>
  </PageHeader>

  <section aria-labelledby="atalhos-titulo" class="mb-6">
    <h2 id="atalhos-titulo" class="mb-3 text-lg font-bold text-ink">{{ t('inicio.atalhos') }}</h2>
    <p v-if="!atalhos.length" class="text-muted">{{ t('inicio.semAtalhos') }}</p>
    <ul v-else class="grid grid-cols-2 gap-3 lg:grid-cols-3">
      <li v-for="(item, indice) in atalhos" :key="item.to" class="flex">
        <RouterLink
          :to="item.to"
          class="flex w-full flex-col items-center gap-2 rounded-xl border border-line bg-surface p-4 text-center shadow-sm transition-colors hover:border-accent sm:p-5"
        >
          <span class="flex size-14 items-center justify-center rounded-full" :class="cores[indice % cores.length]">
            <AppIcon :name="item.icon" :size="30" />
          </span>
          <span class="font-bold text-ink">{{ t(item.labelKey) }}</span>
          <span v-if="item.descriptionKey" class="text-sm text-muted">{{ t(item.descriptionKey) }}</span>
        </RouterLink>
      </li>
    </ul>
  </section>

  <div class="grid gap-4 lg:grid-cols-2">
    <Card :title="t('inicio.sessao.title')" icon="clock">
      <dl class="divide-y divide-line text-sm">
        <div class="flex flex-wrap justify-between gap-2 py-2">
          <dt class="text-muted">{{ t('inicio.sessao.perfil') }}</dt>
          <dd class="font-semibold">{{ perfil ? t(`common.perfis.${perfil}`) : '' }}</dd>
        </div>
        <div class="flex flex-wrap justify-between gap-2 py-2">
          <dt class="text-muted">{{ t('inicio.sessao.validaAte') }}</dt>
          <dd class="font-semibold tabular-nums">{{ sessaoAte }}</dd>
        </div>
        <div class="flex flex-wrap justify-between gap-2 py-2">
          <dt class="text-muted">{{ t('inicio.sessao.aparelhoAte') }}</dt>
          <dd class="font-semibold tabular-nums">{{ aparelhoAte }}</dd>
        </div>
      </dl>
      <p class="mt-2 text-sm text-muted">{{ t('inicio.sessao.renovacao') }}</p>
    </Card>

    <Card :title="t('inicio.sistema.title')" icon="shield">
      <div role="status" class="flex flex-col items-start gap-3">
        <StatusTag :tone="tons[sistema]">{{ t(`inicio.sistema.${sistema}`) }}</StatusTag>
        <p class="text-sm text-muted">{{ t(`inicio.sistema.${descricoes[sistema]}`) }}</p>
      </div>
      <AppButton variant="secondary" class="mt-3" :disabled="sistema === 'verificando'" @click="verificar">
        {{ t('inicio.sistema.verificar') }}
      </AppButton>
    </Card>
  </div>

  <figure class="mt-6 rounded-xl border-l-4 border-gold bg-gold-soft px-5 py-4 text-center">
    <blockquote class="font-serif text-lg text-ink italic">“{{ t('inicio.versiculo') }}”</blockquote>
    <figcaption class="mt-1 text-sm text-gold-ink">{{ t('inicio.referencia') }}</figcaption>
  </figure>
</template>

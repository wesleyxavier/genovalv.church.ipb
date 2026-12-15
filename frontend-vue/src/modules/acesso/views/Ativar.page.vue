<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import CampoIcone from '../components/CampoIcone.vue'
import MarcaPainel from '../components/MarcaPainel.vue'
import { ativarDeps } from '../deps'
import { tokenDoEndereco } from '../use-cases/ativar'
import { useAtivacaoViewModel } from '../viewmodels/useAtivacao.viewmodel'

const { t, te } = useI18n()
const router = useRouter()
const token = tokenDoEndereco(useRoute().hash)
const { erro, ativando, pendentes, ativar } = useAtivacaoViewModel({
  deps: ativarDeps,
  tr: { t: (key, params) => t(key, params ?? {}), te },
  token,
  aoEntrar: () => router.replace('/'),
})
</script>

<template>
  <div class="flex min-h-dvh flex-col md:flex-row">
    <MarcaPainel :saudacao="t('acesso.ativar.bemVindo')" />
    <main id="conteudo" tabindex="-1" class="flex flex-1 items-start justify-center bg-surface px-5 py-6 md:items-center md:py-12">
      <div class="w-full max-w-sm">
        <h1 class="text-2xl font-extrabold text-ink sm:text-3xl">{{ t('acesso.ativar.title') }}</h1>
        <p class="mt-2 text-muted">{{ token ? t('acesso.ativar.descricao') : t('acesso.ativar.semToken') }}</p>

        <p v-if="erro" class="mt-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
          <AppIcon name="alert" />
          {{ t(erro.key, erro.params) }}
        </p>
        <p v-if="pendentes" class="mt-4 flex items-start gap-2 rounded-lg bg-gold-soft p-3 text-sm text-gold-ink">
          <AppIcon name="clock" />
          {{ t('acesso.ativar.pendentes', { total: pendentes }) }}
        </p>

        <form class="mt-5 flex flex-col gap-3" @submit.prevent="ativar">
          <CampoIcone icon="lock" type="password" disabled :label="t('acesso.ativar.novaSenha')" />
          <CampoIcone icon="lock" type="password" disabled :label="t('acesso.ativar.confirmarSenha')" />
          <p class="text-sm text-muted">{{ t('acesso.ativar.senhaAjuda') }}</p>
          <AppButton type="submit" :disabled="!token" :loading="ativando">{{ t('acesso.ativar.confirmar') }}</AppButton>
        </form>

        <div class="mt-4 flex flex-col items-center">
          <RouterLink v-if="!token || erro" to="/recuperar" class="inline-flex min-h-11 items-center rounded-lg font-semibold text-accent-strong underline-offset-4 hover:underline">
            {{ t('acesso.ativar.pedirOutro') }}
          </RouterLink>
          <RouterLink to="/acesso" class="inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong underline-offset-4 hover:underline">
            <span aria-hidden="true">←</span> {{ t('acesso.voltarLogin') }}
          </RouterLink>
        </div>
      </div>
    </main>
  </div>
</template>

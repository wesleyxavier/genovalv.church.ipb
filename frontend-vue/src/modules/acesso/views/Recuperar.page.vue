<script setup lang="ts">
import { nextTick, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import CampoIcone from '../components/CampoIcone.vue'
import MarcaPainel from '../components/MarcaPainel.vue'
import { sessaoDeps } from '../deps'
import { useLinkViewModel } from '../viewmodels/useLink.viewmodel'

const { t, te } = useI18n()
const link = useLinkViewModel({ repo: sessaoDeps.repo, tr: { t: (key, params) => t(key, params ?? {}), te } })
const { email, enviado, erro, erros, enviando } = link

const formulario = ref<HTMLFormElement | null>(null)
async function enviar() {
  await link.enviar()
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
</script>

<template>
  <div class="flex min-h-dvh flex-col md:flex-row">
    <MarcaPainel estreito />
    <main id="conteudo" tabindex="-1" class="flex flex-1 items-start justify-center bg-surface px-5 py-8 md:items-center">
      <div class="w-full max-w-sm text-center">
        <span class="mx-auto flex size-20 items-center justify-center rounded-full bg-accent-soft text-accent-strong">
          <AppIcon name="mail" :size="40" />
        </span>
        <h1 class="mt-4 text-2xl font-extrabold text-ink">{{ t('acesso.recuperar.title') }}</h1>
        <p class="mt-2 text-muted">{{ t('acesso.recuperar.descricao') }}</p>

        <p v-if="erro" class="mt-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-left text-sm font-medium text-danger">
          <AppIcon name="alert" />
          {{ t(erro.key, erro.params) }}
        </p>

        <form ref="formulario" novalidate class="mt-5 flex flex-col gap-3 text-left" @submit.prevent="enviar">
          <CampoIcone
            v-model="email"
            icon="mail"
            type="email"
            autocomplete="email"
            maxlength="120"
            :label="t('acesso.email')"
            :error="erros.email ? t(erros.email) : undefined"
          />
          <p class="text-sm text-muted">{{ t('acesso.semSenhaAjuda') }}</p>
          <AppButton type="submit" :loading="enviando">{{ t('acesso.recuperar.enviar') }}</AppButton>
          <p v-if="enviado" class="flex items-start gap-2 rounded-lg bg-accent-soft p-3 text-sm text-ink">
            <AppIcon name="check" />
            {{ t('acesso.linkEnviado') }}
          </p>
        </form>

        <RouterLink to="/acesso" class="mt-4 inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong underline-offset-4 hover:underline">
          <span aria-hidden="true">←</span> {{ t('acesso.voltarLogin') }}
        </RouterLink>
      </div>
    </main>
  </div>
</template>

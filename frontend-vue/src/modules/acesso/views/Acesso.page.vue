<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import { focarPrimeiroInvalido } from '@/shared/helpers/dom'
import CampoIcone from '../components/CampoIcone.vue'
import MarcaPainel from '../components/MarcaPainel.vue'
import { lembranca, sessaoDeps } from '../deps'
import { useAcessoViewModel } from '../viewmodels/useAcesso.viewmodel'
import { useLinkViewModel } from '../viewmodels/useLink.viewmodel'

const { t, te } = useI18n()
const route = useRoute()
const router = useRouter()
const tr = { t: (key: string, params?: Record<string, unknown>) => t(key, params ?? {}), te }
const { usuarios, carregando, erro, entrando, modoDev, carregar, entrar } = useAcessoViewModel({
  deps: sessaoDeps,
  tr,
  navegar: (destino) => router.replace(destino),
  destino: route.query.destino,
})
const link = useLinkViewModel({ repo: sessaoDeps.repo, tr, lembranca })
const { email, lembrar, enviado, erro: erroLink, erros, enviando } = link
onMounted(carregar)

const formulario = ref<HTMLFormElement | null>(null)
async function enviar() {
  await link.enviar()
  await nextTick()
  if (formulario.value) focarPrimeiroInvalido(formulario.value)
}
</script>

<template>
  <div class="flex min-h-dvh flex-col md:flex-row">
    <MarcaPainel />
    <main id="conteudo" tabindex="-1" class="flex flex-1 items-start justify-center bg-surface px-5 py-6 md:items-center md:py-12">
      <div class="w-full max-w-sm">
        <h1 class="text-2xl font-extrabold text-ink sm:text-3xl">{{ t('acesso.title') }}</h1>
        <p class="mt-2 text-muted">{{ t('acesso.explicacao') }}</p>

        <p v-if="route.query.expirada" class="mt-4 flex items-start gap-2 rounded-lg bg-gold-soft p-3 text-sm text-gold-ink">
          <AppIcon name="clock" />
          {{ t('acesso.sessaoExpirada') }}
        </p>
        <p v-if="erro ?? erroLink" class="mt-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
          <AppIcon name="alert" />
          {{ t((erro ?? erroLink)!.key, (erro ?? erroLink)!.params) }}
        </p>

        <form ref="formulario" novalidate class="mt-5 flex flex-col gap-3" @submit.prevent="enviar">
          <CampoIcone
            v-model="email"
            icon="mail"
            type="email"
            autocomplete="email"
            maxlength="120"
            :label="t('acesso.email')"
            :error="erros.email ? t(erros.email) : undefined"
          />
          <CampoIcone icon="lock" type="password" disabled :label="t('acesso.senha')" :hint="t('acesso.semSenhaAjuda')" />
          <div class="flex flex-wrap items-center justify-between gap-x-3">
            <label class="flex min-h-11 cursor-pointer items-center gap-2 text-sm font-medium text-ink">
              <input v-model="lembrar" type="checkbox" class="size-5 accent-brand" />
              {{ t('acesso.lembrar') }}
            </label>
            <RouterLink to="/recuperar" class="inline-flex min-h-11 items-center rounded-lg text-sm font-semibold text-accent-strong underline-offset-4 hover:underline">
              {{ t('acesso.esqueci') }}
            </RouterLink>
          </div>
          <AppButton type="submit" :loading="enviando">{{ t('acesso.enviarLink') }}</AppButton>
          <p v-if="enviado" class="flex items-start gap-2 rounded-lg bg-accent-soft p-3 text-sm text-ink">
            <AppIcon name="check" />
            {{ t('acesso.linkEnviado') }}
          </p>
          <AppButton variant="secondary" disabled>{{ t('acesso.google') }}</AppButton>
          <p class="text-center text-sm text-muted">{{ t('acesso.googleAjuda') }}</p>
        </form>

        <p class="mt-3 flex flex-wrap items-center justify-center gap-x-1.5 text-sm text-muted">
          {{ t('acesso.primeiroAcesso') }}
          <RouterLink to="/ativar" class="inline-flex min-h-11 items-center rounded-lg font-semibold text-accent-strong underline-offset-4 hover:underline">
            {{ t('acesso.cliqueAqui') }}
          </RouterLink>
        </p>

        <section v-if="modoDev" class="mt-4 border-t border-line pt-4" :aria-label="t('acesso.desenvolvimento')">
          <h2 class="text-sm font-bold text-ink">{{ t('acesso.desenvolvimento') }}</h2>
          <p class="flex items-center gap-2 text-sm text-muted">
            <AppIcon name="shield" :size="16" />
            {{ t('acesso.semSenha') }}
          </p>
          <p v-if="carregando" role="status" class="mt-3 text-muted">{{ t('common.carregando') }}</p>
          <EmptyState v-else-if="!usuarios.length" icon="user" :title="t('acesso.semUsuarios')" :description="t('acesso.semUsuariosDica')">
            <AppButton variant="secondary" @click="carregar">{{ t('acesso.tentarNovamente') }}</AppButton>
          </EmptyState>
          <ul v-else :aria-label="t('acesso.usuarios')" class="mt-3 grid grid-cols-2 gap-2">
            <li v-for="usuario in usuarios" :key="usuario.id">
              <button
                type="button"
                class="flex min-h-14 w-full items-center gap-2 rounded-xl border border-line bg-surface px-2 py-1.5 text-left shadow-sm transition-colors hover:border-accent hover:bg-accent-soft disabled:opacity-60"
                :disabled="entrando !== null"
                :aria-busy="entrando === usuario.id || undefined"
                @click="entrar(usuario)"
              >
                <Avatar :nome="usuario.nome_exibicao" />
                <span class="flex min-w-0 flex-1 flex-col">
                  <span class="truncate text-sm font-bold text-ink"><span class="sr-only">{{ t('acesso.entrarComo') }} </span>{{ usuario.nome_exibicao }}</span>
                  <span class="truncate text-xs text-muted">{{ t(`common.perfis.${usuario.perfil}`) }}</span>
                </span>
              </button>
            </li>
          </ul>
        </section>
      </div>
    </main>
  </div>
</template>

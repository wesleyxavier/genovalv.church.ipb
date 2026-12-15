<script setup lang="ts">
import { onMounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppLogo from '@/shared/components/atoms/AppLogo.vue'
import Card from '@/shared/components/molecules/Card.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import { useOnline } from '@/shared/composables/useOnline'
import { session } from '@/shared/session/session'
import { sessaoDeps } from '../deps'
import { useBloqueioViewModel } from '../viewmodels/useBloqueio.viewmodel'

const { t, te } = useI18n()
const route = useRoute()
const router = useRouter()
const online = useOnline()
const { reconectando, reconectar } = useBloqueioViewModel(
  sessaoDeps,
  { t: (key, params) => t(key, params ?? {}), te },
  // Repete o guard para a rota atual, agora com a sessão resolvida.
  () => router.replace({ path: route.path, query: route.query, force: true }),
)
watch(online, (agora) => agora && reconectar())
onMounted(() => (document.title = `${t('acesso.bloqueado.title')} · Genova Church`))
</script>

<template>
  <header class="on-dark flex items-center justify-center gap-3 bg-topbar p-4 text-on-green">
    <AppLogo />
    <span class="text-xl font-extrabold">Genova <span class="text-gold-on-dark">Church</span></span>
  </header>
  <main id="conteudo" tabindex="-1" class="mx-auto w-full max-w-lg p-5">
    <h1 class="mb-4 text-center text-2xl font-extrabold text-ink">{{ t('acesso.bloqueado.title') }}</h1>
    <Card>
      <EmptyState icon="offline" :title="t(`acesso.bloqueado.${session.status === 'offline' ? 'offline' : 'indisponivel'}`)">
        <AppButton :loading="reconectando" @click="reconectar">{{ t('acesso.bloqueado.reconectar') }}</AppButton>
      </EmptyState>
    </Card>
  </main>
</template>

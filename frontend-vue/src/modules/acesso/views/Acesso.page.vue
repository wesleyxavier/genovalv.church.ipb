<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import EmptyState from '@/shared/components/molecules/EmptyState.vue'
import MarcaPainel from '../components/MarcaPainel.vue'
import { sessaoDeps } from '../deps'
import { useAcessoViewModel } from '../viewmodels/useAcesso.viewmodel'

const { t, te } = useI18n()
const route = useRoute()
const router = useRouter()
const { usuarios, carregando, erro, entrando, carregar, entrar } = useAcessoViewModel({
  deps: sessaoDeps,
  tr: { t: (key, params) => t(key, params ?? {}), te },
  navegar: (destino) => router.replace(destino),
  destino: route.query.destino,
})
onMounted(carregar)
</script>

<template>
  <div class="flex min-h-dvh flex-col md:flex-row">
    <MarcaPainel />
    <main id="conteudo" tabindex="-1" class="flex flex-1 items-start justify-center bg-surface px-5 py-6 md:items-center md:py-12">
      <div class="w-full max-w-md">
        <h1 class="text-2xl font-extrabold text-ink sm:text-3xl">{{ t('acesso.title') }}</h1>
        <p class="mt-2 text-muted">{{ t('acesso.explicacao') }}</p>

        <p v-if="route.query.expirada" class="mt-4 flex items-start gap-2 rounded-lg bg-gold-soft p-3 text-sm text-gold-ink">
          <AppIcon name="clock" />
          {{ t('acesso.sessaoExpirada') }}
        </p>
        <p v-if="erro" class="mt-4 flex items-start gap-2 rounded-lg bg-danger-soft p-3 text-sm font-medium text-danger">
          <AppIcon name="alert" />
          {{ t(erro.key, erro.params) }}
        </p>

        <p v-if="carregando" role="status" class="mt-6 text-muted">{{ t('common.carregando') }}</p>
        <EmptyState v-else-if="!usuarios.length" icon="user" :title="t('acesso.semUsuarios')" :description="t('acesso.semUsuariosDica')">
          <AppButton variant="secondary" @click="carregar">{{ t('acesso.tentarNovamente') }}</AppButton>
        </EmptyState>
        <ul v-else :aria-label="t('acesso.usuarios')" class="mt-5 flex flex-col gap-2">
          <li v-for="usuario in usuarios" :key="usuario.id">
            <button
              type="button"
              class="flex min-h-14 w-full items-center gap-3 rounded-xl border border-line bg-surface px-3 py-2 text-left shadow-sm transition-colors hover:border-accent hover:bg-accent-soft disabled:opacity-60"
              :disabled="entrando !== null"
              :aria-busy="entrando === usuario.id || undefined"
              @click="entrar(usuario)"
            >
              <Avatar :nome="usuario.nome_exibicao" />
              <span class="flex flex-1 flex-col">
                <span class="font-bold text-ink"><span class="sr-only">{{ t('acesso.entrarComo') }} </span>{{ usuario.nome_exibicao }}</span>
                <span class="text-sm text-muted">{{ t(`common.perfis.${usuario.perfil}`) }}</span>
              </span>
              <span class="text-accent"><AppIcon name="chevron" /></span>
            </button>
          </li>
        </ul>
        <p class="mt-4 flex items-center justify-center gap-2 text-sm text-muted">
          <AppIcon name="shield" :size="16" />
          {{ t('acesso.semSenha') }}
        </p>
      </div>
    </main>
  </div>
</template>

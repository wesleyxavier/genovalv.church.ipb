<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { outbox } from '@/infrastructure/offline'
import { sairDeps } from '@/modules/acesso/deps'
import { useLogoutViewModel } from '@/modules/acesso/viewmodels/useLogout.viewmodel'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import AppLogo from '@/shared/components/atoms/AppLogo.vue'
import Avatar from '@/shared/components/atoms/Avatar.vue'
import Drawer from '@/shared/components/organisms/Drawer.vue'
import Modal from '@/shared/components/organisms/Modal.vue'
import { useHighContrast } from '@/shared/composables/useHighContrast'
import { useOnline } from '@/shared/composables/useOnline'
import { iniciais } from '@/shared/helpers/format'
import { filtrarMenu, itensDaBarraInferior } from '@/shared/helpers/registry'
import { enviarMutacao } from '@/shared/http/enviarMutacao'
import { session } from '@/shared/session/session'
import { ativo } from './ativo'
import { registry } from './module-registry'
import NavList from './NavList.vue'

const { t, te } = useI18n()
const route = useRoute()
const router = useRouter()
const online = useOnline()
const contraste = useHighContrast()

const itens = computed(() =>
  filtrarMenu(
    registry.menu,
    (acao) => session.pode(acao),
    (acao) => session.escopo(acao),
  ),
)
const barra = computed(() => itensDaBarraInferior(itens.value))
const perfil = computed(() => (session.perfil ? t(`common.perfis.${session.perfil}`) : ''))
const nome = computed(() => session.usuario?.nome_exibicao ?? '')

const gaveta = ref(false)
watch(() => route.path, () => (gaveta.value = false))

const { saindo, pendentes, sair, fechar } = useLogoutViewModel({
  deps: sairDeps,
  tr: { t: (key, params) => t(key, params ?? {}), te },
  aoSair: () => router.replace({ name: 'acesso' }),
})

function sairPelaGaveta() {
  gaveta.value = false
  void sair()
}

// Ao abrir a aplicação e quando a conexão volta: os módulos preparam os dados offline e a
// Outbox é enviada. Os módulos vêm antes, para observarem o resultado do envio.
async function sincronizar() {
  for (const tarefa of registry.sincronizadores) {
    if (session.pode(tarefa.acao)) await tarefa.executar().catch(() => undefined)
  }
  await outbox.flush(enviarMutacao)
}
watch(online, (agora) => agora && void sincronizar(), { immediate: true })
</script>

<template>
  <div class="flex min-h-dvh flex-col">
    <header class="on-dark no-print sticky top-0 z-30 flex min-h-16 items-center gap-2 border-b border-gold/50 bg-topbar px-3 text-on-green sm:px-5">
      <RouterLink to="/" :aria-label="t('shell.paginaInicial')" class="flex min-h-11 items-center gap-2 rounded-lg">
        <AppLogo :size="34" />
        <span class="text-lg font-extrabold whitespace-nowrap">Genova <span class="text-gold-on-dark">Church</span></span>
      </RouterLink>
      <div class="ml-auto flex items-center gap-2">
        <p v-if="!online" class="flex items-center gap-1.5 rounded-full bg-gold-soft px-2.5 py-1 text-xs font-semibold text-gold-ink">
          <AppIcon name="offline" :size="14" />
          {{ t('shell.offline') }}
        </p>
        <button
          type="button"
          class="flex size-11 items-center justify-center rounded-lg hover:bg-green-active"
          :aria-label="t('shell.altoContraste')"
          :aria-pressed="contraste.ativo.value"
          :title="t('shell.altoContraste')"
          @click="contraste.alternar"
        >
          <AppIcon name="contrast" :size="22" />
        </button>
        <div class="hidden text-right text-xs leading-tight sm:block" aria-hidden="true">
          <p class="font-bold">{{ nome }}</p>
          <p>{{ perfil }}</p>
        </div>
        <RouterLink
          to="/perfil"
          :aria-label="t('shell.usuarioAtual', { iniciais: iniciais(nome), nome, perfil })"
          class="flex size-11 items-center justify-center rounded-full"
        >
          <Avatar :nome="nome" tone="light" />
        </RouterLink>
      </div>
    </header>

    <div class="flex flex-1">
      <div class="on-dark no-print hidden w-56 shrink-0 border-r border-gold/30 bg-green text-on-green md:block">
        <nav :aria-label="t('shell.menuPrincipal')" class="sticky top-16 max-h-[calc(100dvh-4rem)] overflow-y-auto py-3">
          <NavList :itens="itens" :saindo="saindo" @sair="sair" />
        </nav>
      </div>
      <main id="conteudo" tabindex="-1" class="min-w-0 flex-1 px-4 pt-5 pb-28 sm:px-6 md:pb-10 lg:px-10">
        <div class="mx-auto max-w-5xl">
          <RouterView />
        </div>
      </main>
    </div>

    <nav
      :aria-label="t('shell.navegacaoInferior')"
      class="on-dark no-print fixed inset-x-0 bottom-0 z-30 border-t border-gold/50 bg-green pb-[env(safe-area-inset-bottom)] text-on-green md:hidden"
    >
      <ul class="flex">
        <li v-for="item in barra" :key="item.to" class="min-w-0 flex-1">
          <RouterLink
            :to="item.to"
            :aria-current="ativo(route.path, item.to) ? 'page' : undefined"
            class="flex min-h-16 flex-col items-center justify-center gap-1 border-t-4 text-xs font-semibold"
            :class="ativo(route.path, item.to) ? 'border-gold bg-green-active' : 'border-transparent'"
          >
            <AppIcon :name="item.icon" :size="22" />
            {{ t(item.labelKey) }}
          </RouterLink>
        </li>
        <li class="min-w-0 flex-1">
          <button
            type="button"
            class="flex min-h-16 w-full flex-col items-center justify-center gap-1 border-t-4 border-transparent text-xs font-semibold"
            aria-haspopup="dialog"
            :aria-expanded="gaveta"
            :aria-label="t('shell.abrirMenu')"
            @click="gaveta = true"
          >
            <AppIcon name="menu" :size="22" />
            {{ t('shell.mais') }}
          </button>
        </li>
      </ul>
    </nav>

    <Drawer :open="gaveta" :label="t('shell.menu')" @close="gaveta = false">
      <nav :aria-label="t('shell.menuPrincipal')">
        <NavList :itens="itens" :saindo="saindo" @sair="sairPelaGaveta" @navegar="gaveta = false" />
      </nav>
    </Drawer>

    <Modal :open="pendentes !== null" :title="t('acesso.bloqueio.title')" @close="fechar">
      <p>{{ t('acesso.bloqueio.descricao', { total: pendentes ?? 0 }) }}</p>
      <p class="mt-2 text-muted">{{ t('acesso.bloqueio.orientacao') }}</p>
      <template #footer>
        <AppButton variant="secondary" @click="fechar">{{ t('acesso.bloqueio.continuar') }}</AppButton>
        <AppButton :loading="saindo" @click="sair">{{ t('acesso.bloqueio.tentar') }}</AppButton>
      </template>
    </Modal>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { encerrarDeps } from '@/modules/acesso/deps'
import { useLogoutViewModel } from '@/modules/acesso/viewmodels/useLogout.viewmodel'
import LinkBotao from '@/modules/membros/components/LinkBotao.vue'
import AppButton from '@/shared/components/atoms/AppButton.vue'
import AppIcon from '@/shared/components/atoms/AppIcon.vue'
import Card from '@/shared/components/molecules/Card.vue'
import PageHeader from '@/shared/components/molecules/PageHeader.vue'
import Modal from '@/shared/components/organisms/Modal.vue'

const { t, te } = useI18n()
const router = useRouter()
const { saindo, pendentes, sair } = useLogoutViewModel({
  deps: encerrarDeps,
  tr: { t: (key, params) => t(key, params ?? {}), te },
  aoSair: () => router.replace({ name: 'acesso' }),
})
const confirmando = ref(false)
function encerrar() {
  confirmando.value = false
  void sair()
}
const CAMPOS = ['atual', 'nova', 'confirmar'] as const
</script>

<template>
  <div class="mx-auto max-w-2xl">
    <RouterLink to="/perfil" class="mb-2 inline-flex min-h-11 items-center gap-1 rounded-lg font-semibold text-accent-strong">
      <span aria-hidden="true">←</span> {{ t('perfil.voltar') }}
    </RouterLink>
    <PageHeader :title="t('perfil.senha.title')" />

    <Card class="mb-4">
      <!-- Sem `form`, `name` nem valor: nada é lido, enviado ou guardado. -->
      <div class="flex flex-col gap-3">
        <div v-for="campo in CAMPOS" :key="campo" class="flex flex-col gap-1.5">
          <label :for="`senha-${campo}`" class="text-sm font-semibold text-ink">{{ t(`perfil.senha.${campo}`) }}</label>
          <div class="relative">
            <input :id="`senha-${campo}`" type="password" disabled aria-describedby="senha-aviso" class="min-h-11 w-full cursor-not-allowed rounded-lg border border-line-strong bg-cream py-2 pr-10 pl-3 text-ink" />
            <span class="pointer-events-none absolute inset-y-0 right-3 flex items-center text-muted"><AppIcon name="eye" :size="18" /></span>
          </div>
        </div>
        <p id="senha-aviso" class="flex items-start gap-2 text-sm text-muted">
          <AppIcon name="lock" :size="16" />
          {{ t('perfil.senha.aviso') }}
        </p>
        <div class="flex flex-wrap justify-end gap-3">
          <LinkBotao to="/perfil" variant="secondary">{{ t('perfil.senha.cancelar') }}</LinkBotao>
          <AppButton disabled>{{ t('perfil.senha.salvar') }}</AppButton>
        </div>
      </div>
    </Card>

    <Card :title="t('perfil.senha.sessoes')" icon="shield">
      <p class="mb-3 text-muted">{{ t('perfil.senha.sessoesAjuda') }}</p>
      <p v-if="pendentes !== null" class="mb-3 rounded-lg bg-gold-soft p-3 text-sm text-gold-ink">
        {{ t('acesso.bloqueio.descricao', { total: pendentes }) }} {{ t('acesso.bloqueio.orientacao') }}
      </p>
      <AppButton variant="danger" :loading="saindo" @click="confirmando = true">{{ t('perfil.senha.encerrar') }}</AppButton>
    </Card>

    <Modal :open="confirmando" :title="t('perfil.senha.encerrar')" @close="confirmando = false">
      <p>{{ t('perfil.senha.confirmarTexto') }}</p>
      <template #footer>
        <AppButton variant="secondary" @click="confirmando = false">{{ t('perfil.senha.cancelar') }}</AppButton>
        <AppButton variant="danger" @click="encerrar">{{ t('perfil.senha.confirmarAcao') }}</AppButton>
      </template>
    </Modal>
  </div>
</template>

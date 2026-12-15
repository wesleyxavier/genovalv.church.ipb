<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import Bloqueado from '@/modules/acesso/views/Bloqueado.page.vue'
import SkipLink from '@/shared/components/atoms/SkipLink.vue'
import LiveAnnouncer from '@/shared/components/organisms/LiveAnnouncer.vue'
import { session } from '@/shared/session/session'
import AppShell from './AppShell.vue'

const route = useRoute()
const bloqueado = computed(() => session.status === 'offline' || session.status === 'indisponivel')
</script>

<template>
  <SkipLink />
  <Bloqueado v-if="bloqueado" />
  <RouterView v-else-if="route.meta.layout === 'blank'" />
  <AppShell v-else-if="session.status === 'ativa'" />
  <LiveAnnouncer />
</template>

import { createApp } from 'vue'
import App from '@/app/App.vue'
import { i18n } from '@/app/i18n'
import { createAppRouter } from '@/app/router'
import '@/app/styles.css'
import { registrarServiceWorker } from '@/infrastructure/pwa/register-sw'
import { useHighContrast } from '@/shared/composables/useHighContrast'
import { useTema } from '@/shared/composables/useTema'
import { api } from '@/shared/http/apiClient'
import { devUser } from '@/shared/session/devUser'
import { session } from '@/shared/session/session'

useHighContrast().restaurar()
useTema().restaurar()

const router = createAppRouter()

// Sessão expirada durante o uso: pede novo acesso sem apagar a Outbox.
api.onUnauthorized(() => {
  if (session.status !== 'ativa') return
  devUser.clear()
  session.encerrar()
  void router.push({ name: 'acesso', query: { expirada: '1', destino: router.currentRoute.value.fullPath } })
})

const app = createApp(App).use(router).use(i18n)
router.isReady().then(() => app.mount('#app'))
registrarServiceWorker()

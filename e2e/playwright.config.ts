import { defineConfig, devices } from '@playwright/test'

/**
 * Roda no service `tools`, que compartilha a rede do `app`:
 * docker compose --profile tools run --rm -w /workspace/e2e tools sh -c "npm ci && npx playwright test"
 */
export default defineConfig({
  testDir: './specs',
  outputDir: './test-results',
  globalSetup: './fixtures/global-setup.ts',
  fullyParallel: false,
  workers: 1,
  forbidOnly: true,
  reporter: [['list']],
  use: {
    baseURL: process.env.BASE_URL ?? 'http://localhost:8787',
    locale: 'pt-BR',
    timezoneId: 'America/Sao_Paulo',
    // Campos nativos de data e hora seguem o idioma do processo do navegador, não o `locale`.
    launchOptions: {
      args: ['--lang=pt-BR'],
      env: { ...(process.env as Record<string, string>), LANG: 'pt_BR.UTF-8', LANGUAGE: 'pt_BR' },
    },
    trace: 'retain-on-failure',
  },
  projects: [
    { name: 'desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1280, height: 800 } } },
    { name: 'mobile', use: { ...devices['Pixel 7'] } },
  ],
})

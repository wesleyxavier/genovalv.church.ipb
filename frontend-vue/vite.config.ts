/// <reference types="vitest/config" />
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { fileURLToPath, URL } from 'node:url'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig, type Plugin } from 'vite'

/** Gera `sw.js` com a lista do app shell (design D33). `/api` nunca entra no cache. */
function serviceWorker(): Plugin {
  const template = fileURLToPath(new URL('./src/infrastructure/pwa/sw.template.js', import.meta.url))
  const publicos = ['/manifest.webmanifest', '/icons/icon.svg', '/icons/icon-192.png', '/icons/icon-512.png']
  return {
    name: 'genova-sw',
    apply: 'build',
    generateBundle(_, bundle) {
      // O servidor de assets redireciona `/index.html` para `/`; o shell é cacheado como `/`.
      const gerados = Object.keys(bundle).filter((nome) => nome !== 'index.html')
      const arquivos = ['/', ...publicos, ...gerados.map((nome) => `/${nome}`)]
      const lista = [...new Set(arquivos)].filter((nome) => !nome.endsWith('.map')).sort()
      const codigo = readFileSync(template, 'utf8')
      const versao = createHash('sha256').update(lista.join('|') + codigo).digest('hex').slice(0, 12)
      this.emitFile({
        type: 'asset',
        fileName: 'sw.js',
        source: codigo.replace('__VERSAO__', versao).replace('__ARQUIVOS__', JSON.stringify(lista)),
      })
    },
  }
}

export default defineConfig({
  plugins: [vue(), tailwindcss(), serviceWorker()],
  resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
  define: {
    __VUE_OPTIONS_API__: false,
    __VUE_PROD_DEVTOOLS__: false,
    __VUE_PROD_HYDRATION_MISMATCH_DETAILS__: false,
    __VUE_I18N_FULL_INSTALL__: true,
    __VUE_I18N_LEGACY_API__: false,
    __INTLIFY_PROD_DEVTOOLS__: false,
  },
  build: { assetsInlineLimit: 0, modulePreload: { polyfill: false } },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.spec.ts'],
    restoreMocks: true,
    coverage: {
      provider: 'v8',
      include: ['src/**/viewmodels/**/*.ts', 'src/**/use-cases/**/*.ts', 'src/shared/helpers/**/*.ts'],
      exclude: ['**/*.spec.ts'],
      reporter: ['text'],
      thresholds: { lines: 100, functions: 100, branches: 100, statements: 100 },
    },
  },
})

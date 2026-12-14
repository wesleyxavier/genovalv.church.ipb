/** Base do E2E: acesso por perfil, menu, `axe` e captura de evidências. */
import { execFileSync } from 'node:child_process'
import { resolve } from 'node:path'
import AxeBuilder from '@axe-core/playwright'
import { expect, type Locator, type Page, test as base } from '@playwright/test'

export type Perfil =
  | 'Administrador'
  | 'Secretaria'
  | 'Tesouraria'
  | 'Professor da EBD'
  | 'Líder de célula'
  | 'Líder de ministério'
  | 'Membro'

export const ADMIN_ID = '01930000-0000-7000-8000-000000000002'
const evidencias = (versao: string) => resolve(__dirname, `../../docs/${versao}/evidencias`)
/** Telas do design (change `telas-design`) ficam na pasta da versão 11.1.0. */
const pasta = (arquivo: string) => evidencias(/^\d\d-(acesso|perfil|comunicados|eventos|painel|admin)-/.test(arquivo) ? '11.1.0' : '11.0.0')

/** `E2E_RESET=1`: cada teste parte do banco recriado com o seed (usado nos quality gates). */
export const LIMPO = process.env.E2E_RESET === '1'
/** `AAAA-MM` de `meses` atrás, em São Paulo. */
export function mesAnterior(meses: number): string {
  const [ano, mes] = new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' })
    .format(new Date())
    .split('-')
    .map(Number)
  return new Date(Date.UTC(ano!, mes! - 1 - meses, 15)).toISOString().slice(0, 7)
}
/** Sufixo que evita nomes repetidos quando o banco persiste entre testes. */
export const marca = () => (LIMPO ? '' : ` ${Math.floor(Math.random() * 90_000) + 10_000}`)

interface Fixtures {
  entrar: (perfil?: Perfil) => Promise<void>
  /** Navegação principal: barra lateral no desktop, gaveta no celular. */
  abrirMenu: () => Promise<Locator>
  axe: () => Promise<void>
  /** Grava `NN-<modulo>-<tela>-{desktop,mobile}.png` com a página inteira. */
  capturar: (nome: string) => Promise<void>
  violacoesCsp: string[]
  bancoLimpo: void
}

export const test = base.extend<Fixtures>({
  bancoLimpo: [
    // eslint-disable-next-line no-empty-pattern
    async ({}, use) => {
      if (LIMPO) {
        execFileSync('node', [resolve(__dirname, '../../scripts/reset-db.mjs')], { stdio: 'inherit' })
      }
      await use()
    },
    { auto: true },
  ],

  violacoesCsp: [
    async ({ page }, use) => {
      const violacoes: string[] = []
      page.on('console', (msg) => {
        if (msg.text().includes('Content Security Policy')) violacoes.push(msg.text())
      })
      page.on('pageerror', (erro) => violacoes.push(erro.message))
      await use(violacoes)
      expect(violacoes, 'sem violação de CSP nem erro de página').toEqual([])
    },
    { auto: true },
  ],

  entrar: async ({ page }, use) => {
    await use(async (perfil = 'Administrador') => {
      await page.goto('/acesso')
      await page.getByRole('button', { name: new RegExp(`^Entrar como .* ${perfil}$`) }).click()
      await expect(page.getByRole('heading', { level: 1, name: /^Olá/ })).toBeVisible()
    })
  },

  abrirMenu: async ({ page, isMobile }, use) => {
    await use(async () => {
      if (isMobile) await page.getByRole('button', { name: 'Mais opções do menu' }).click()
      return page.getByRole('navigation', { name: 'Menu principal' })
    })
  },

  axe: async ({ page }, use) => {
    await use(async () => {
      const resultado = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
        .analyze()
      const resumo = resultado.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(', ')}`)
      expect(resumo).toEqual([])
    })
  },

  capturar: async ({ page }, use, testInfo) => {
    await use((nome) => capturar(page, `${nome}-${testInfo.project.name}`))
  },
})

/** Aumenta o viewport para a altura do conteúdo: a navegação fixa fica no rodapé da imagem. */
async function capturar(page: Page, arquivo: string) {
  const viewport = page.viewportSize()!
  await page.evaluate(() => document.fonts.ready)
  const altura = await page.evaluate(() => document.documentElement.scrollHeight)
  await page.setViewportSize({ width: viewport.width, height: Math.max(viewport.height, altura) })
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur())
  await page.screenshot({ path: `${pasta(arquivo)}/${arquivo}.png`, animations: 'disabled', scale: 'css' })
  await page.setViewportSize(viewport)
}

/** Espera o Service Worker assumir a página e o pacote offline chegar ao IndexedDB. */
export async function prontoParaOffline(page: Page, chave: string) {
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready
    if (!navigator.serviceWorker.controller) {
      await new Promise((resolve) => navigator.serviceWorker.addEventListener('controllerchange', resolve))
    }
  })
  await expect
    .poll(async () => (await lerArmazenamento(page)).cache.some((r) => r.id.startsWith(chave)))
    .toBe(true)
}

/** Conteúdo bruto do IndexedDB, com os bytes cifrados lidos como texto. */
export function lerArmazenamento(page: Page) {
  return page.evaluate(async () => {
    // Abrir um banco inexistente o criaria vazio, e a aplicação não criaria mais as tabelas.
    if (!(await indexedDB.databases()).some((d) => d.name === 'genova')) return { cache: [], outbox: [] }
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open('genova')
      request.onsuccess = () => resolve(request.result)
      request.onerror = () => reject(request.error)
    })
    const ler = (store: string) =>
      new Promise<Record<string, unknown>[]>((resolve) => {
        const request = db.transaction(store).objectStore(store).getAll()
        request.onsuccess = () => resolve(request.result)
      })
    const cache = await ler('cache')
    const outbox = await ler('outbox')
    db.close()
    const texto = (registro: unknown) =>
      JSON.stringify(registro, (_, v) => (v instanceof ArrayBuffer ? new TextDecoder().decode(v) : v))
    return {
      cache: cache.map((r) => ({ id: String(r.id), texto: texto(r) })),
      outbox: outbox.map((r) => ({ id: String(r.id), status: String(r.status), texto: texto(r) })),
    }
  })
}

export { expect }

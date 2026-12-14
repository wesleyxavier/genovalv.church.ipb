/** Base do E2E: acesso por perfil, menu, `axe` e captura de evidências. */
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
const EVIDENCIAS = resolve(__dirname, '../../docs/11.0.0/evidencias')

interface Fixtures {
  entrar: (perfil?: Perfil) => Promise<void>
  /** Navegação principal: barra lateral no desktop, gaveta no celular. */
  abrirMenu: () => Promise<Locator>
  axe: () => Promise<void>
  /** Grava `NN-<modulo>-<tela>-{desktop,mobile}.png` com a página inteira. */
  capturar: (nome: string) => Promise<void>
  violacoesCsp: string[]
}

export const test = base.extend<Fixtures>({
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
  await page.screenshot({ path: `${EVIDENCIAS}/${arquivo}.png`, animations: 'disabled', scale: 'css' })
  await page.setViewportSize(viewport)
}

export { expect }

import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import type { Page } from '@playwright/test'
import { expect, marca, test } from '../fixtures/test'

const SECRETARIA = '01930000-0000-7000-8000-000000000102'
const MEMBRO = '01930000-0000-7000-8000-000000000107'

/** A aplicação não aceita SVG: o desenho próprio vira PNG antes do envio. */
async function figura(page: Page): Promise<Buffer> {
  const svg = readFileSync(resolve(__dirname, '../fixtures/imagem-comunicado.svg'), 'utf8')
  const tela = await page.context().newPage()
  await tela.setViewportSize({ width: 800, height: 400 })
  await tela.setContent(`<style>body{margin:0}</style>${svg}`)
  const png = await tela.screenshot({ scale: 'css' })
  await tela.close()
  return png
}

test.describe('comunicados', () => {
  test('secretaria publica com imagem, edita e retira', async ({ page, entrar, abrirMenu, axe, capturar }) => {
    await entrar('Secretaria')
    const menu = await abrirMenu()
    await menu.getByRole('link', { name: 'Comunicados' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Comunicados' })).toBeVisible()
    await expect(page.getByRole('link', { name: /Culto de Natal/ })).toContainText('Novo')
    await expect(page.getByRole('link', { name: /Novas turmas da EBD/ })).toContainText('Rascunho')
    await axe()
    await capturar('03-comunicados-lista')

    await page.getByRole('link', { name: 'Novo aviso' }).click()
    await page.getByRole('button', { name: 'Publicar' }).click()
    await expect(page.getByText('Informe o título, de 3 a 120 caracteres.')).toBeVisible()
    await expect(page.getByLabel(/^Título/)).toBeFocused()
    // Os erros ficam até o próximo envio: a evidência parte de um formulário limpo.
    await page.reload()

    const titulo = `Cantata de Natal${marca()}`
    await page.getByLabel(/^Título/).fill(titulo)
    await page.getByLabel(/^Conteúdo/).fill('Venha celebrar conosco o nascimento de Jesus!\nDomingo, no templo.')
    await page
      .getByLabel('Imagem', { exact: true })
      .setInputFiles({ name: 'natal.png', mimeType: 'image/png', buffer: await figura(page) })
    await axe()
    await capturar('03-comunicados-novo')

    await page.getByRole('button', { name: 'Publicar' }).click()
    await expect(page.getByRole('heading', { level: 1, name: titulo })).toBeVisible()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Comunicado publicado.')
    const imagem = page.getByRole('img', { name: `Imagem do comunicado ${titulo}` })
    await expect.poll(() => imagem.evaluate((i: HTMLImageElement) => i.naturalWidth)).toBe(800)
    await axe()
    await capturar('03-comunicados-detalhe')

    await page.getByRole('link', { name: 'Editar' }).click()
    await expect(page.getByText('Este comunicado tem uma imagem.')).toBeVisible()
    await page.getByLabel('Validade').fill('2099-12-25')
    await axe()
    await capturar('03-comunicados-editar')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByText('Válido até 25/12/2099')).toBeVisible()

    await page.getByRole('button', { name: 'Retirar' }).click()
    await page.getByRole('dialog').getByRole('button', { name: 'Retirar' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Comunicado retirado.')
    await expect(page.getByText('Retirado', { exact: true })).toBeVisible()
  })

  test('membro consulta somente o publicado e o HTML não executa', async ({ page, entrar, axe, capturar }) => {
    const titulo = `Aviso com marcação${marca()}`
    const conteudo = '<img src=x onerror="window.invadido = true">'
    const criado = await page.request.post('/api/comunicados', {
      headers: { 'x-dev-user-id': SECRETARIA },
      data: { titulo, conteudo, publicar: true },
    })
    expect(criado.status()).toBe(201)
    const recusado = await page.request.post('/api/comunicados', {
      headers: { 'x-dev-user-id': MEMBRO },
      data: { titulo, conteudo },
    })
    expect(recusado.status()).toBe(403)

    await entrar('Membro')
    await page.goto('/comunicados')
    await expect(page.getByRole('link', { name: /Culto de Natal/ })).toBeVisible()
    await expect(page.getByText('Novas turmas da EBD')).toHaveCount(0)
    await expect(page.getByRole('link', { name: 'Novo aviso' })).toHaveCount(0)
    await axe()
    await capturar('03-comunicados-lista-membro')

    await page.getByRole('link', { name: new RegExp(titulo) }).click()
    await expect(page.getByText(conteudo)).toBeVisible()
    await expect(page.getByRole('link', { name: 'Editar' })).toHaveCount(0)
    expect(await page.evaluate(() => (window as { invadido?: boolean }).invadido)).toBeUndefined()
  })
})

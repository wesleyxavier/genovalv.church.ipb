import { expect, test } from '../fixtures/test'

/** Usuário fictício sem acesso especial, do `seed-demo`. */
const CONVIDADO = '01930000-0000-7000-8000-000000000210'

test.describe('acesso: telas do design', () => {
  test('login: senha e Google desabilitados, link com resposta neutra', async ({ page, axe, capturar }) => {
    await page.goto('/acesso')
    await expect(page.getByRole('button', { name: /^Entrar como/ })).toHaveCount(7)
    await expect(page.getByLabel('Senha', { exact: true })).toBeDisabled()
    await expect(page.getByRole('button', { name: 'Entrar com Google' })).toBeDisabled()
    await axe()
    await capturar('01-acesso-login')

    await page.getByRole('button', { name: 'Entrar', exact: true }).click()
    await expect(page.getByLabel('E-mail')).toBeFocused()

    await page.getByLabel('E-mail').fill('nao-cadastrado@example.com')
    await page.getByRole('button', { name: 'Entrar', exact: true }).click()
    await expect(page.getByText('Se o e-mail estiver cadastrado')).toBeVisible()
  })

  test('recuperar: a resposta não revela o cadastro', async ({ page, axe, capturar }) => {
    await page.goto('/acesso')
    await page.getByRole('link', { name: 'Esqueci minha senha' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Recuperar senha' })).toBeVisible()
    await page.getByLabel('E-mail').fill('pessoa7@example.com')
    await page.getByRole('button', { name: 'Enviar link' }).click()
    await expect(page.getByText('Se o e-mail estiver cadastrado')).toBeVisible()
    await axe()
    await capturar('01-acesso-recuperar')
  })

  test('primeiro acesso: convite do cadastro até a sessão', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto(`/membros/${CONVIDADO}`)
    await page.getByRole('button', { name: 'Convidar para o sistema' }).click()
    await expect(page.getByText('Convite criado.')).toBeVisible()
    await axe()
    await capturar('01-acesso-convite')

    await page.getByRole('link', { name: 'Abrir o link do convite' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Ative sua conta' })).toBeVisible()
    await expect(page.getByLabel('Nova senha')).toBeDisabled()
    await expect(page.getByLabel('Confirmar senha')).toBeDisabled()
    await axe()
    await capturar('01-acesso-ativar')
    const endereco = page.url()

    await page.getByRole('button', { name: 'Ativar conta' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Olá, Exemplo 10!' })).toBeVisible()

    // O convite vale uma única vez.
    await page.goto('/acesso')
    await page.goto(endereco)
    await page.getByRole('button', { name: 'Ativar conta' }).click()
    await expect(page.getByRole('link', { name: 'Pedir um novo link' })).toBeVisible()
  })

  test('ativação sem convite orienta a pedir outro link', async ({ page, axe }) => {
    await page.goto('/ativar')
    await expect(page.getByRole('button', { name: 'Ativar conta' })).toBeDisabled()
    await expect(page.getByRole('link', { name: 'Pedir um novo link' })).toBeVisible()
    await axe()
  })
})

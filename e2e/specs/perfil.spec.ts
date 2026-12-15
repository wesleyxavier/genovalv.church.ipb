import { expect, marca, test } from '../fixtures/test'

/** Usuários fictícios sem família no `seed-demo`. */
const SEM_FAMILIA = '01930000-0000-7000-8000-000000000220'

test.describe('perfil do membro', () => {
  test('meu perfil com dados pessoais e família', async ({ page, entrar, abrirMenu, axe, capturar }) => {
    await entrar('Membro')
    const menu = await abrirMenu()
    await menu.getByRole('link', { name: 'Meu perfil' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Meu Perfil' })).toBeVisible()
    await expect(page.getByText('pessoa7@example.com')).toBeVisible()
    await expect(page.getByText('12/01/1985')).toBeVisible()
    await axe()
    await capturar('02-perfil-dados')

    await page.getByRole('tab', { name: 'Família' }).click()
    await expect(page.getByText('Família Exemplo Um')).toBeVisible()
    await expect(page.getByText('Pessoa Exemplo 10')).toBeVisible()
    await axe()
    await capturar('02-perfil-familia')
  })

  test('edita somente os próprios dados', async ({ page, entrar, axe, capturar }) => {
    await entrar('Membro')
    await page.goto('/perfil')
    await page.getByRole('link', { name: 'Editar' }).click()
    await expect(page.getByLabel('E-mail')).toHaveAttribute('readonly', '')
    await page.getByLabel('Telefone').fill('(11) 98888-7777')
    await axe()
    await capturar('02-perfil-editar')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByText('(11) 98888-7777')).toBeVisible()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Dados atualizados.')

    // A API recusa campo que não é da própria pessoa.
    const resposta = await page.request.put('/api/perfil', {
      headers: { 'x-dev-user-id': '01930000-0000-7000-8000-000000000107' },
      data: { nome_completo: 'Pessoa Exemplo 7', perfil: 'Admin' },
    })
    expect(resposta.status()).toBe(403)
  })

  test('senha desativada e encerramento das sessões', async ({ page, entrar, axe, capturar }) => {
    await entrar('Membro')
    await page.goto('/perfil')
    await page.getByRole('link', { name: 'Alterar senha' }).click()
    await expect(page.getByLabel('Senha atual')).toBeDisabled()
    await expect(page.getByLabel('Nova senha', { exact: true })).toBeDisabled()
    await expect(page.getByRole('button', { name: 'Salvar' })).toBeDisabled()
    await axe()
    await capturar('02-perfil-senha')

    await page.getByRole('button', { name: 'Encerrar todas as sessões' }).click()
    await page.getByRole('dialog').getByRole('button', { name: 'Encerrar sessões' }).click()
    await expect(page).toHaveURL(/\/acesso$/)
  })

  test('secretaria agrupa a família e vê a coluna na lista', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.goto(`/membros/${SEM_FAMILIA}`)
    await page.getByRole('tab', { name: 'Família' }).click()
    await expect(page.getByText('não está agrupada em uma família')).toBeVisible()
    const nome = `Família Exemplo Três${marca()}`
    await page.getByLabel('Agrupar na família').selectOption('nova')
    await page.getByLabel(/^Nome da família/).fill(nome)
    await page.getByRole('button', { name: 'Salvar família' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Família atualizada.')
    await expect(page.locator('p', { hasText: nome })).toBeVisible()
    await axe()
    await capturar('02-perfil-membro-familia')

    await page.goto('/membros')
    await expect(page.getByRole('table', { name: 'Membros' })).toContainText('Família Exemplo Um')
    await axe()
    await capturar('02-perfil-membros-lista')

    await page.goto('/membros/novo')
    await expect(page.getByLabel('Data de nascimento')).toBeVisible()
    await expect(page.getByRole('link', { name: 'Fechar' })).toBeVisible()
    await axe()
    await capturar('02-perfil-membro-novo')
  })
})

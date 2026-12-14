import { expect, test } from '../fixtures/test'

const PROFESSOR = '01930000-0000-7000-8000-000000000104'

test.describe('administração', () => {
  test('admin altera permissão, bloqueia e libera um acesso', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/usuarios')
    await expect(page.getByRole('heading', { level: 1, name: 'Usuários e Permissões' })).toBeVisible()
    const lista = page.getByRole('list', { name: 'Usuários' })
    await expect(lista).toContainText('Pessoa Exemplo 2')
    await axe()
    await capturar('06-admin-usuarios')

    const gerenciar = page.getByRole('button', { name: 'Gerenciar Pessoa Exemplo 4' })
    await gerenciar.click()
    const dialogo = page.getByRole('dialog', { name: 'Pessoa Exemplo 4' })
    await axe()
    await capturar('06-admin-usuario-acoes')
    await dialogo.getByRole('button', { name: 'Bloquear acesso' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Acesso bloqueado.')
    await expect(lista.getByRole('listitem').filter({ hasText: 'Pessoa Exemplo 4' })).toContainText('Bloqueado')
    const barrado = await page.request.get('/api/auth/me', { headers: { 'x-dev-user-id': PROFESSOR } })
    expect(barrado.status()).toBe(401)

    await gerenciar.click()
    await dialogo.getByRole('button', { name: 'Liberar acesso' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Acesso liberado.')

    await gerenciar.click()
    await dialogo.getByLabel('Perfil de acesso').selectOption('Tesouraria')
    await dialogo.getByRole('button', { name: 'Salvar permissão' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Permissão atualizada.')

    // Sobre si mesmo nada muda.
    await page.getByRole('button', { name: 'Gerenciar Pessoa Exemplo 1', exact: true }).click()
    await expect(page.getByRole('dialog')).toContainText('não pode alterar o seu próprio acesso')
  })

  test('histórico mostra autor e ação, com filtro', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/auditoria')
    const lista = page.getByRole('list', { name: 'Atividades registradas' })
    await expect(lista).toContainText('Publicou aviso')
    await expect(lista).toContainText('Atribuiu permissão')
    await expect(lista).toContainText('Entrou no sistema')
    await axe()
    await capturar('06-admin-auditoria')

    await page.getByLabel('Usuário').selectOption({ label: 'Pessoa Exemplo 2' })
    await expect(lista).not.toContainText('Atribuiu permissão')
    await expect(lista).toContainText('Publicou aviso')
  })

  test('relatórios com contribuições para quem vê o financeiro', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/relatorios')
    await expect(page.getByRole('region', { name: 'Membros Ativos' })).toBeVisible()
    await expect(page.getByRole('region', { name: 'Contribuições' })).toContainText('Total')
    await expect(page.getByRole('button', { name: 'Exportar PDF' })).toBeVisible()
    await axe()
    await capturar('06-admin-relatorios')
  })

  test('secretaria não vê contribuições', async ({ page, entrar }) => {
    await entrar('Secretaria')
    await page.goto('/relatorios')
    await expect(page.getByRole('region', { name: 'Eventos do Mês' })).toBeVisible()
    await expect(page.getByRole('region', { name: 'Contribuições' })).toHaveCount(0)
  })

  test('dados da igreja e tema escuro', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/configuracoes')
    await expect(page.getByLabel('Nome da igreja')).toHaveValue('Igreja Exemplo')
    await expect(page.getByText('Sistema operacional')).toBeVisible()
    await axe()
    await capturar('06-admin-configuracoes')

    await page.getByLabel('Endereço').fill('Rua Exemplo, 456')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Configurações salvas.')

    await page.getByLabel('Tema do Sistema').selectOption('escuro')
    await expect(page.locator('html')).toHaveClass(/escuro/)
    await page.reload()
    await expect(page.locator('html')).toHaveClass(/escuro/)
    await expect(page.getByText('Sistema operacional')).toBeVisible()
    await axe()
    await capturar('06-admin-configuracoes-escuro')

    await page.goto('/')
    await expect(page.getByRole('region', { name: 'Tarefas Pendentes' })).toBeVisible()
    await axe()
    await capturar('06-admin-painel-escuro')
  })

  test('tema automático segue o aparelho', async ({ page, entrar }) => {
    await page.emulateMedia({ colorScheme: 'dark' })
    await entrar('Membro')
    await expect(page.locator('html')).toHaveClass(/escuro/)
    await page.emulateMedia({ colorScheme: 'light' })
    await expect(page.locator('html')).not.toHaveClass(/escuro/)

    await page.goto('/configuracoes')
    await expect(page.getByText('Somente o Admin altera estes dados.')).toBeVisible()
  })
})

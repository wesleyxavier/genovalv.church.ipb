import { expect, test } from '../fixtures/test'

test.describe('painel', () => {
  test('membro vê atalhos, próximos eventos e avisos', async ({ page, entrar, axe, capturar }) => {
    await entrar('Membro')
    await expect(page.getByRole('link', { name: /Meus Eventos/ })).toContainText('1 inscrição')
    await expect(page.getByRole('region', { name: 'Próximos Eventos' })).toContainText('Culto de Oração')
    await expect(page.getByRole('region', { name: 'Avisos' })).toContainText('Culto de Natal')
    // O design prevê "Pedidos de Oração", que não faz parte desta versão.
    await expect(page.getByText('Pedidos de Oração')).toHaveCount(0)
    await expect(page.getByRole('region', { name: 'Tarefas Pendentes' })).toHaveCount(0)
    await axe()
    await capturar('05-painel-membro')
  })

  test('administração vê contadores e tarefas derivadas dos dados', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    const tarefas = page.getByRole('region', { name: 'Tarefas Pendentes' })
    await expect(tarefas.getByRole('link', { name: /comunicados em rascunho/ })).toBeVisible()
    await expect(tarefas.getByRole('link', { name: /eventos em rascunho/ })).toBeVisible()
    await expect(page.getByRole('link', { name: /\d+ Membros/ })).toBeVisible()
    await expect(page.getByRole('region', { name: /^Aniversariantes de/ })).toBeVisible()
    await axe()
    await capturar('05-painel-administrativo')

    await tarefas.getByRole('link', { name: /convites sem uso/ }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Usuários e Permissões' })).toBeVisible()
  })

  test('aniversariantes do mês', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.getByRole('link', { name: 'Ver todos os aniversariantes' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Aniversariantes' })).toBeVisible()
    await expect(page.getByText('Pessoa Exemplo 15')).toBeVisible()
    await axe()
    await capturar('05-painel-aniversariantes')
  })

  test('membro não acessa o painel administrativo nem os aniversariantes', async ({ page, entrar }) => {
    await entrar('Membro')
    const cabecalho = { 'x-dev-user-id': '01930000-0000-7000-8000-000000000107' }
    for (const caminho of ['/api/painel/administrativo', '/api/aniversariantes', '/api/usuarios', '/api/auditoria']) {
      expect((await page.request.get(caminho, { headers: cabecalho })).status(), caminho).toBe(403)
    }
    await page.goto('/aniversariantes')
    await expect(page.getByRole('heading', { level: 1, name: 'Acesso restrito' })).toBeVisible()
  })
})

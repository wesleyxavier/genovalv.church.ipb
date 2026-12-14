import type { Page } from '@playwright/test'
import { ADMIN_ID, expect, test } from '../fixtures/test'

const SEED_MEMBRO = '01930000-0000-7000-8000-000000000107'

/** CPF sintético de prefixo 000, único por execução, com dígitos verificadores válidos. */
function cpfFicticio(): string {
  const digitos = `000${String(Math.floor(Math.random() * 900_000) + 100_000)}`.split('').map(Number)
  for (const tamanho of [9, 10]) {
    const soma = digitos.slice(0, tamanho).reduce((acc, d, i) => acc + d * (tamanho + 1 - i), 0)
    digitos.push(((soma * 10) % 11) % 10)
  }
  return digitos.join('')
}

const sufixo = () => String(Math.floor(Math.random() * 90_000) + 10_000)
const titulo = (page: Page, nome: string | RegExp) => page.getByRole('heading', { level: 1, name: nome })

/** Cadastra pela API, como o Admin fictício. */
async function cadastrar(page: Page, nome: string): Promise<string> {
  const resposta = await page.request.post('/api/membros', {
    headers: { 'x-dev-user-id': ADMIN_ID },
    data: {
      nome_completo: nome,
      nome_exibicao: 'Exemplo',
      cpf: cpfFicticio(),
      telefone: '11900000000',
      email: 'e2e@example.com',
      consentimento_lgpd_versao: '1.0',
    },
  })
  expect(resposta.status()).toBe(201)
  return (await resposta.json()).id as string
}

test.describe('membros: lista e cadastro', () => {
  test('lista paginada com busca, filtros e CPF mascarado', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/membros')
    await expect(titulo(page, 'Membros')).toBeVisible()
    const tabela = page.getByRole('table', { name: 'Membros' })
    await expect(tabela.getByRole('row').nth(1)).toBeVisible()
    await expect(page.getByRole('navigation', { name: 'Paginação' })).toContainText('Página 1 de')

    await page.getByRole('searchbox').fill('Pessoa Exemplo 1')
    await page.getByRole('button', { name: 'Buscar' }).click()
    await expect(tabela.getByRole('link', { name: 'Pessoa Exemplo 10' })).toBeVisible()
    await expect(tabela).toContainText(/\*\*\*\.\d{3}\.\d{3}-\*\*/)
    await expect(tabela).not.toContainText(/\d{3}\.\d{3}\.\d{3}-\d{2}/)
    await axe()
    await capturar('02-membros-lista')

    await page.getByRole('searchbox').fill('%_nao-existe')
    await page.getByRole('button', { name: 'Buscar' }).click()
    await expect(page.getByText('Nenhum membro encontrado')).toBeVisible()
    await axe()

    await page.getByRole('searchbox').fill('')
    await page.getByLabel('Situação').selectOption('inativos')
    await expect(tabela.getByRole('row').nth(1)).toContainText('Inativo')
  })

  test('cadastro valida consentimento, CPF duplicado e abre a ficha', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.goto('/membros')
    await page.getByRole('link', { name: 'Novo membro' }).click()
    await expect(titulo(page, 'Novo membro')).toBeFocused()
    await expect(page.getByLabel('Perfil de acesso')).toHaveCount(0)

    const nome = `Pessoa Cadastrada ${sufixo()}`
    const cpf = cpfFicticio()
    await page.getByLabel(/^Nome completo/).fill(nome)
    await page.getByLabel(/^Nome de exibição/).fill('Cadastrada')
    await page.getByLabel('CPF').fill(cpf)
    await page.getByLabel('E-mail').fill('cadastro@example.com')
    await page.getByLabel('Telefone').fill('(11) 90000-0000')
    await page.getByRole('button', { name: 'Salvar' }).click()

    const consentimento = page.getByRole('checkbox', { name: /consentimento LGPD/ })
    await expect(consentimento).toBeFocused()
    await expect(page.getByTestId('anuncio-assertive')).toContainText('consentimento LGPD é obrigatório')
    await axe()
    await capturar('02-membros-formulario')

    await consentimento.check()
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(titulo(page, nome)).toBeVisible()
    await expect(page.getByText('(11) 90000-0000')).toBeVisible()

    await page.goto('/membros/novo')
    await page.getByLabel(/^Nome completo/).fill(`Outra ${nome}`)
    await page.getByLabel(/^Nome de exibição/).fill('Outra')
    await page.getByLabel('CPF').fill(cpf)
    await page.getByRole('checkbox', { name: /consentimento LGPD/ }).check()
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByLabel('CPF')).toBeFocused()
    await expect(page.getByLabel('CPF')).toHaveAttribute('aria-invalid', 'true')
  })
})

test.describe('membros: ficha e LGPD', () => {
  test('ficha com abas e edição', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto(`/membros/${SEED_MEMBRO}`)
    await expect(titulo(page, 'Pessoa Exemplo 7')).toBeVisible()
    await expect(page.getByText('000.000.007-', { exact: false })).toBeVisible()
    await axe()
    await capturar('02-membros-ficha')

    await page.getByRole('tab', { name: 'Dados' }).focus()
    await page.keyboard.press('ArrowRight')
    await expect(page.getByRole('tab', { name: 'Vínculos' })).toHaveAttribute('aria-selected', 'true')
    await axe()

    const id = await cadastrar(page, `Pessoa Editavel ${sufixo()}`)
    await page.goto(`/membros/${id}`)
    await page.getByRole('link', { name: 'Editar' }).click()
    await expect(page.getByLabel('Perfil de acesso')).toBeVisible()
    await expect(page.getByLabel('E-mail')).toHaveValue('e2e@example.com')
    const novoNome = `Pessoa Editada ${sufixo()}`
    await page.getByLabel(/^Nome completo/).fill(novoNome)
    await page.getByLabel('Vínculo').selectOption('CONGREGADO')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(titulo(page, novoNome)).toBeVisible()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Cadastro atualizado.')
  })

  test('inativar, reativar, exportar e anonimizar', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    const nome = `Pessoa Retencao ${sufixo()}`
    const id = await cadastrar(page, nome)
    await page.goto(`/membros/${id}`)
    await page.getByRole('tab', { name: 'Privacidade' }).click()
    await expect(page.getByText('Sem data prevista')).toBeVisible()

    await page.getByRole('button', { name: 'Inativar' }).click()
    await page.getByRole('dialog', { name: 'Inativar membro' }).getByRole('button', { name: 'Inativar' }).click()
    await expect(page.getByRole('button', { name: 'Reativar' })).toBeVisible()
    await expect(page.getByText('Sem data prevista')).toHaveCount(0)
    await axe()
    await capturar('02-membros-privacidade')

    await page.getByRole('button', { name: 'Reativar' }).click()
    await page.getByRole('dialog', { name: 'Reativar membro' }).getByRole('button', { name: 'Reativar' }).click()
    await expect(page.getByText('Sem data prevista')).toBeVisible()

    await page.getByRole('link', { name: 'Exportar dados' }).click()
    await expect(titulo(page, 'Exportação dos dados do titular')).toBeVisible()
    await expect(page.getByText(nome)).toBeVisible()
    await expect(page.getByText('Nenhuma contribuição registrada')).toBeVisible()
    await axe()
    await capturar('02-membros-exportacao')
    await page.emulateMedia({ media: 'print' })
    await expect(page.getByRole('button', { name: 'Imprimir ou salvar em PDF' })).toBeHidden()
    await expect(page.getByRole('navigation', { name: 'Menu principal' })).toBeHidden()
    await page.emulateMedia({ media: 'screen' })

    await page.getByRole('link', { name: 'Voltar à ficha' }).click()
    await page.getByRole('tab', { name: 'Privacidade' }).click()
    await page.getByRole('button', { name: 'Anonimizar' }).click()
    const dialogo = page.getByRole('dialog', { name: 'Anonimizar membro' })
    const confirmar = dialogo.getByRole('button', { name: 'Anonimizar definitivamente' })
    await expect(confirmar).toBeDisabled()
    await dialogo.getByRole('checkbox').check()
    await axe()
    await capturar('02-membros-anonimizacao')
    await confirmar.click()
    await expect(titulo(page, 'Membro Anonimizado')).toBeVisible()
    await expect(page.getByRole('link', { name: 'Editar' })).toHaveCount(0)
    await expect(page.getByRole('button', { name: 'Anonimizar' })).toHaveCount(0)
  })
})

test.describe('membros: perfis restritos', () => {
  test('membro vê somente o próprio cadastro (perfil)', async ({ page, entrar, axe, capturar }) => {
    await entrar('Membro')
    await page.goto('/membros')
    const tabela = page.getByRole('table', { name: 'Membros' })
    await expect(tabela.getByRole('row')).toHaveCount(2)
    await expect(tabela.getByRole('columnheader', { name: 'CPF' })).toHaveCount(0)
    await expect(page.getByRole('link', { name: 'Novo membro' })).toHaveCount(0)

    await page.getByRole('link', { name: 'Meu cadastro' }).click()
    await expect(titulo(page, 'Pessoa Exemplo 7')).toBeVisible()
    await expect(page.getByText('000.000.007-', { exact: false })).toBeVisible()
    await expect(page.getByRole('link', { name: 'Editar' })).toHaveCount(0)
    await axe()
    await capturar('02-membros-perfil')

    await page.goto('/membros/novo')
    await expect(titulo(page, 'Acesso restrito')).toBeVisible()
    await page.goto(`/membros/${ADMIN_ID}`)
    await expect(page.getByTestId('anuncio-assertive')).toHaveText('Registro não encontrado.')
  })

  test('tesouraria recebe somente dados básicos de terceiros', async ({ page, entrar, axe, capturar }) => {
    await entrar('Tesouraria')
    await page.goto(`/membros/${SEED_MEMBRO}`)
    await expect(titulo(page, 'Pessoa Exemplo 7')).toBeVisible()
    await expect(page.getByText('não são exibidos para o seu perfil')).toBeVisible()
    await expect(page.getByRole('tab')).toHaveCount(0)
    await expect(page.locator('main')).not.toContainText('@example.com')
    await axe()
    await capturar('02-membros-ficha-basica')
  })

  test('secretaria não altera o administrador', async ({ page, entrar }) => {
    await entrar('Secretaria')
    await page.goto(`/membros/${ADMIN_ID}`)
    await expect(titulo(page, 'Pessoa Exemplo 1')).toBeVisible()
    await expect(page.getByRole('link', { name: 'Editar' })).toHaveCount(0)
    const resposta = await page.request.post(`/api/membros/${ADMIN_ID}/inativacao`, {
      headers: { 'x-dev-user-id': '01930000-0000-7000-8000-000000000102' },
    })
    expect(resposta.status()).toBe(403)
  })
})

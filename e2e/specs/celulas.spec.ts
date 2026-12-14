import type { Page } from '@playwright/test'
import { ADMIN_ID, expect, test } from '../fixtures/test'

/** Usuários e membros fictícios do seed. */
const LIDER_ID = '01930000-0000-7000-8000-000000000105'
const GRUPO_VIDA = '01930000-0000-7000-8000-000000000601'
const GRUPO_ESPERANCA = '01930000-0000-7000-8000-000000000602'
const HEADERS = { 'x-dev-user-id': ADMIN_ID }

const sufixo = () => String(Math.floor(Math.random() * 9_000) + 1_000)
const titulo = (page: Page, nome: string) => page.getByRole('heading', { level: 1, name: nome })

// Grupos criados pelos testes são desativados ao final.
const criados: { id: string; nome: string }[] = []
test.afterEach(async ({ request }) => {
  for (const { id, nome } of criados.splice(0)) {
    await request.put(`/api/celulas/${id}`, { headers: HEADERS, data: { ...grupo(nome), ativa: false } })
  }
})

const grupo = (nome: string) => ({
  nome,
  lider_id: LIDER_ID,
  anfitriao_nome: 'Casa Exemplo',
  dia_semana: 2,
  horario: '20:00',
})

async function criarGrupo(page: Page, base: string) {
  const nome = `${base} ${sufixo()}`
  const resposta = await page.request.post('/api/celulas', { headers: HEADERS, data: grupo(nome) })
  expect(resposta.status()).toBe(201)
  const id = (await resposta.json()).id as string
  criados.push({ id, nome })
  return { id, nome }
}

test.describe('células', () => {
  test('cards dos grupos e detalhe com participantes e reuniões', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/celulas')
    await expect(titulo(page, 'Células')).toBeVisible()
    await expect(page.getByRole('heading', { level: 2, name: 'Grupo Vida' })).toBeVisible()
    await expect(page.getByText('Quarta-feira · 20:00 · Casa Exemplo do Centro')).toBeVisible()
    await axe()
    await capturar('05-celulas-lista')

    await page.getByRole('link', { name: 'Ver grupo Grupo Vida' }).click()
    await expect(titulo(page, 'Grupo Vida')).toBeVisible()
    await expect(page.getByText('Pessoa Exemplo 10')).toBeVisible()
    await expect(page.getByTestId('reuniao').first()).toContainText('presentes')
    await axe()
    await capturar('05-celulas-detalhe')
  })

  test('secretaria cria o grupo e gere participantes', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.goto('/celulas')
    await page.getByRole('link', { name: 'Novo grupo' }).click()
    await expect(titulo(page, 'Novo grupo')).toBeVisible()
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByLabel(/^Nome do grupo/)).toBeFocused()
    await page.reload()

    const nome = `Grupo Novo ${sufixo()}`
    await page.getByLabel(/^Nome do grupo/).fill(nome)
    await page.getByLabel(/^Líder/).selectOption(LIDER_ID)
    await page.getByLabel(/^Anfitrião ou local/).fill('Casa Exemplo')
    await page.getByLabel(/^Dia da semana/).selectOption('5')
    await axe()
    await capturar('05-celulas-formulario')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(titulo(page, nome)).toBeVisible()
    criados.push({ id: page.url().split('/').at(-1)!, nome })

    await page.getByLabel('Adicionar participante').fill('Exemplo 15')
    await page.getByRole('button', { name: 'Adicionar Pessoa Exemplo 15' }).click()
    await page.getByRole('button', { name: 'Remover Pessoa Exemplo 15 do grupo' }).click()
    await page.getByRole('dialog', { name: 'Remover participante' }).getByRole('button', { name: 'Remover' }).click()
    await expect(page.getByText('Nenhum participante.')).toBeVisible()
  })

  test('líder registra a reunião, corrige e não duplica', async ({ page, entrar, axe, capturar }) => {
    const { id, nome } = await criarGrupo(page, 'Grupo Semeadores')
    await entrar('Líder de célula')
    await page.goto('/celulas')
    await page.getByRole('link', { name: `Registrar reunião de ${nome}` }).click()
    await expect(titulo(page, 'Registrar reunião')).toBeVisible()
    for (let i = 0; i < 3; i++) await page.getByRole('button', { name: 'Aumentar Presentes' }).click()
    await page.getByRole('button', { name: 'Aumentar Visitantes' }).click()
    await page.getByLabel('Oferta (R$)').fill('25,50')
    await page.getByLabel('Pedidos de oração').fill('Pelos novos visitantes.')
    await axe()
    await capturar('05-celulas-reuniao')
    await page.getByRole('button', { name: 'Salvar reunião' }).click()
    await expect(titulo(page, nome)).toBeVisible()
    await expect(page.getByTestId('reuniao')).toHaveCount(1)
    await expect(page.getByTestId('reuniao')).toContainText('3 presentes · 1 visitantes')

    await page.getByRole('link', { name: 'Registrar reunião' }).click()
    await expect(page.getByText('Já existe reunião nesta data')).toBeVisible()
    await page.getByRole('button', { name: 'Aumentar Presentes' }).click()
    await page.getByRole('button', { name: 'Salvar correção' }).click()
    await expect(page.getByTestId('reuniao')).toContainText('4 presentes')
    await expect(page.getByTestId('reuniao')).toHaveCount(1)

    const historico = await (await page.request.get(`/api/celulas/${id}/reunioes`, { headers: HEADERS })).json()
    expect(historico.total).toBe(1)
    expect(historico.items[0].oferta_centavos).toBe(2550)
  })

  test('outra pessoa registra antes: avisa e passa a corrigir', async ({ page, entrar }) => {
    const { id } = await criarGrupo(page, 'Grupo Raízes')
    await entrar('Líder de célula')
    await page.goto(`/celulas/${id}/reuniao`)
    const data = await page.getByLabel(/^Data da reunião/).inputValue()
    const resposta = await page.request.post(`/api/celulas/${id}/reunioes`, {
      headers: HEADERS,
      data: { data_reuniao: data, presentes_qtd: 9 },
    })
    expect(resposta.status()).toBe(201)

    await page.getByRole('button', { name: 'Salvar reunião' }).click()
    await expect(page.getByText('Já existe reunião registrada nesta data').first()).toBeVisible()
    await expect(page.getByLabel('Presentes', { exact: true })).toHaveValue('9')
    await expect(page.getByRole('button', { name: 'Salvar correção' })).toBeVisible()
  })

  test('líder vê somente os próprios grupos e não gerencia', async ({ page, entrar }) => {
    await entrar('Líder de célula')
    await page.goto('/celulas')
    await expect(page.getByRole('heading', { level: 2, name: 'Grupo Vida' })).toBeVisible()
    await expect(page.getByRole('heading', { level: 2, name: 'Grupo Esperança' })).toHaveCount(0)
    await expect(page.getByRole('link', { name: 'Novo grupo' })).toHaveCount(0)
    await page.goto(`/celulas/${GRUPO_VIDA}`)
    await expect(page.getByText('Pessoa Exemplo 10')).toBeVisible()
    await expect(page.getByLabel('Adicionar participante')).toHaveCount(0)
    await page.goto(`/celulas/${GRUPO_ESPERANCA}`)
    await expect(page.getByText('Registro não encontrado')).toBeVisible()
    await page.goto('/celulas/nova')
    await expect(page).toHaveURL(/\/acesso-negado$/)
  })
})

import type { Page } from '@playwright/test'
import { ADMIN_ID, expect, lerArmazenamento, prontoParaOffline, test } from '../fixtures/test'

/** Usuários e membros fictícios do seed. */
const membro = (n: number) => `01930000-0000-7000-8000-0000000002${n}`
const HEADERS = { 'x-dev-user-id': ADMIN_ID }

const sufixo = () => String(Math.floor(Math.random() * 9_000) + 1_000)
const titulo = (page: Page, nome: string) => page.getByRole('heading', { level: 1, name: nome })
const emDias = (dias: number) =>
  new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' }).format(new Date(Date.now() + dias * 86_400_000))
/** Dia livre dos cultos do seed, para não haver conflito entre execuções. */
const diaLivre = () => emDias(20 + Math.floor(Math.random() * 30))

// Cultos criados pelos testes são removidos ao final, com as escalas.
const criados: string[] = []
test.afterEach(async ({ context, request }) => {
  await context.setOffline(false)
  for (const id of criados.splice(0)) {
    const resposta = await request.get(`/api/cultos/${id}/escalas`, { headers: HEADERS })
    if (!resposta.ok()) continue
    for (const item of (await resposta.json()).itens) {
      await request.delete(`/api/escalas/${item.id}`, { headers: HEADERS })
    }
    await request.delete(`/api/cultos/${id}`, { headers: HEADERS })
  }
})

async function criarCulto(page: Page, nome: string, data: string, inicio: string, fim: string) {
  const resposta = await page.request.post('/api/cultos', {
    headers: HEADERS,
    data: { titulo: nome, data_culto: data, horario_inicio: inicio, horario_fim: fim },
  })
  expect(resposta.status()).toBe(201)
  const id = (await resposta.json()).id as string
  criados.push(id)
  return id
}

async function escalar(page: Page, cultoId: string, ministerio: string, funcao: string, pessoa: string) {
  const resposta = await page.request.post(`/api/cultos/${cultoId}/escalas`, {
    headers: HEADERS,
    data: { ministerio, funcao, membro_id: pessoa },
  })
  expect(resposta.status()).toBe(201)
}

test.describe('escalas', () => {
  test('consulta por data e impressão para PDF', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/escalas')
    await expect(titulo(page, 'Escalas')).toBeVisible()
    await expect(page.getByRole('heading', { level: 2, name: 'Culto de Domingo - Manhã' }).first()).toBeVisible()
    await expect(page.getByRole('heading', { level: 3, name: 'Louvor' }).first()).toBeVisible()
    await axe()
    await capturar('04-escalas-lista')

    await page.getByRole('link', { name: 'Imprimir ou PDF' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Escala de cultos' })).toBeVisible()
    await expect(page.getByRole('table').first()).toContainText('Exemplo 10')
    await axe()
    await capturar('04-escalas-impressao')
    await page.emulateMedia({ media: 'print' })
    await expect(page.getByRole('button', { name: 'Imprimir ou salvar em PDF' })).toBeHidden()
    await expect(page.getByRole('navigation', { name: 'Menu principal' })).toBeHidden()
  })

  test('cria culto, escala, bloqueia conflito, confirma, substitui e remove', async ({
    page,
    entrar,
    axe,
    capturar,
  }) => {
    const data = diaLivre()
    const ensaio = `Ensaio geral ${sufixo()}`
    const outro = await criarCulto(page, ensaio, data, '09:00', '11:00')
    await escalar(page, outro, 'Louvor', 'Voz', membro(12))

    await entrar('Secretaria')
    await page.goto('/escalas')
    await page.getByRole('link', { name: 'Novo culto' }).click()
    await expect(titulo(page, 'Novo culto')).toBeVisible()
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByLabel(/^Nome do culto/)).toBeFocused()
    await page.reload()
    const nome = `Culto Especial ${sufixo()}`
    await page.getByLabel(/^Nome do culto/).fill(nome)
    await page.getByLabel(/^Data/).fill(data)
    await page.getByLabel(/^Início/).fill('10:00')
    await page.getByLabel(/^Término/).fill('12:00')
    await axe()
    await capturar('04-escalas-culto-form')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(titulo(page, 'Montar escala')).toBeVisible()
    criados.push(page.url().split('/').at(-1)!)

    await page.getByLabel(/^Ministério/).fill('Louvor')
    await page.getByLabel(/^Ministério/).press('Tab')
    await page.getByLabel(/^Função/).fill('Voz')
    await page.getByLabel(/^Pessoa/).selectOption(membro(12))
    await page.getByRole('button', { name: 'Escalar', exact: true }).click()
    await expect(page.getByText(`já está na escala de ${ensaio} (Louvor), das 09:00 às 11:00`)).toBeVisible()
    await expect(page.getByTestId('item-escala')).toHaveCount(0)
    await axe()
    await capturar('04-escalas-conflito')

    await page.getByLabel(/^Pessoa/).selectOption(membro(10))
    await page.getByRole('button', { name: 'Escalar', exact: true }).click()
    const item = page.getByTestId('item-escala')
    await expect(item).toContainText('Exemplo 10')
    await expect(item).toContainText('A confirmar')
    await item.getByRole('button', { name: 'Confirmar Exemplo 10' }).click()
    await expect(item).toContainText('Confirmado')

    await item.getByRole('button', { name: 'Substituir Exemplo 10' }).click()
    const dialogo = page.getByRole('dialog', { name: 'Substituir na escala' })
    await dialogo.getByLabel(/^Substituto/).selectOption(membro(12))
    await dialogo.getByRole('button', { name: 'Substituir' }).click()
    await expect(dialogo.getByText('já está na escala de')).toBeVisible()
    await dialogo.getByLabel(/^Substituto/).selectOption(membro(13))
    await axe()
    await capturar('04-escalas-substituir')
    await dialogo.getByRole('button', { name: 'Substituir' }).click()
    await expect(item).toContainText('Exemplo 13')
    await expect(item).toContainText('A confirmar')
    await axe()
    await capturar('04-escalas-montar')

    await item.getByRole('button', { name: 'Remover Exemplo 13 da escala' }).click()
    await page.getByRole('dialog', { name: 'Remover da escala' }).getByRole('button', { name: 'Remover' }).click()
    await expect(page.getByTestId('item-escala')).toHaveCount(0)
  })

  test('líder de ministério monta somente a própria equipe', async ({ page, entrar, axe }) => {
    const nome = `Vigília ${sufixo()}`
    const culto = await criarCulto(page, nome, diaLivre(), '21:00', '23:00')
    await escalar(page, culto, 'Recepção', 'Porta', membro(14))

    await entrar('Líder de ministério')
    await page.goto('/escalas')
    await expect(page.getByRole('link', { name: 'Novo culto' })).toHaveCount(0)
    await page.getByRole('link', { name: new RegExp(`^Montar escala de ${nome}`) }).click()
    await expect(page.getByLabel(/^Ministério/)).toHaveValue('Louvor')
    await expect(page.getByRole('button', { name: /^Substituir/ })).toHaveCount(0)
    await page.getByLabel(/^Função/).fill('Violão')
    await page.getByLabel(/^Pessoa/).selectOption(membro(13))
    await page.getByRole('button', { name: 'Escalar', exact: true }).click()
    await expect(page.getByRole('button', { name: 'Substituir Exemplo 13' })).toBeVisible()
    await axe()

    await page.goto('/escalas/ministerios')
    await expect(page).toHaveURL(/\/acesso-negado$/)
  })

  test('secretaria vincula líderes e equipes', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.goto('/escalas/ministerios')
    await expect(page.getByRole('heading', { level: 2, name: 'Louvor' })).toBeVisible()
    await axe()
    await capturar('04-escalas-ministerios')

    const ministerio = `Apoio ${sufixo()}`
    await page.getByLabel(/^Ministério/).fill(ministerio)
    await page.getByLabel(/^Pessoa/).selectOption(membro(17))
    await page.getByRole('button', { name: 'Adicionar' }).click()
    await expect(page.getByRole('heading', { level: 2, name: ministerio })).toBeVisible()
    await page.getByRole('button', { name: `Remover Exemplo 17 de ${ministerio}` }).click()
    await expect(page.getByRole('heading', { level: 2, name: ministerio })).toHaveCount(0)
  })

  test('consulta sem rede com a escala guardada cifrada', async ({
    page,
    context,
    entrar,
    abrirMenu,
    axe,
    capturar,
  }) => {
    await entrar('Membro')
    await prontoParaOffline(page, 'escalas.pacote:')
    const bruto = (await lerArmazenamento(page)).cache.find((r) => r.id.startsWith('escalas.pacote:'))!
    expect(bruto.texto).not.toContain('Culto de Domingo')
    expect(bruto.texto).not.toContain('Louvor')

    await context.setOffline(true)
    const menu = await abrirMenu()
    await menu.getByRole('link', { name: 'Escalas' }).click()
    await expect(page.getByTestId('do-aparelho')).toContainText('Somente consulta')
    await expect(page.getByRole('heading', { level: 2, name: 'Culto de Domingo - Manhã' }).first()).toBeVisible()
    await expect(page.getByRole('heading', { level: 3, name: 'Louvor' }).first()).toBeVisible()
    await axe()
    await capturar('04-escalas-offline')

    await page.getByRole('button', { name: 'Anteriores' }).click()
    await expect(page.getByRole('heading', { level: 2, name: 'Culto de Domingo - Noite' }).first()).toBeVisible()
    await page.getByRole('button', { name: 'Próximos' }).click()
    await page.getByRole('link', { name: 'Imprimir ou PDF' }).click()
    await expect(page.getByRole('table').first()).toBeVisible()
  })
})

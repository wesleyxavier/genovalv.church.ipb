import { readFile } from 'node:fs/promises'
import type { Page } from '@playwright/test'
import { ADMIN_ID, expect, lerArmazenamento, LIMPO, marca, mesAnterior, test } from '../fixtures/test'

// O banco persiste entre execuções e lançamentos são imutáveis: cada teste usa descrições únicas.
const HEADERS = { 'x-dev-user-id': ADMIN_ID }
const FUNDO_GERAL = '01930000-0000-7000-8000-000000000003'
const PROFESSOR_ID = '01930000-0000-7000-8000-000000000104'
const PDF = Buffer.from('%PDF-1.4\n% comprovante ficticio\n')

const hoje = () => new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' }).format(new Date())
const titulo = (page: Page, nome: string | RegExp) => page.getByRole('heading', { level: 1, name: nome })
const item = (page: Page, texto: string) => page.getByTestId('lancamento').filter({ hasText: texto })
const escrita = () => ({ ...HEADERS, 'idempotency-key': crypto.randomUUID() })

function postar(page: Page, competencia: string, descricao: string) {
  return page.request.post('/api/financeiro/lancamentos', {
    headers: escrita(),
    data: {
      tipo: 'ENTRADA',
      fundo_id: FUNDO_GERAL,
      categoria: 'Oferta',
      descricao,
      valor_centavos: 1000,
      competencia,
    },
  })
}

test.describe('financeiro: lançamentos', () => {
  test('visão do mês com totais, ofertas, fundos e repasse', async ({ page, entrar, axe, capturar }) => {
    await entrar('Tesouraria')
    await page.goto('/financeiro')
    await expect(titulo(page, 'Financeiro')).toBeVisible()
    await expect(page.getByTestId('total-entradas')).toContainText('R$')
    await expect(page.getByTestId('total-saidas')).toContainText('R$')
    await expect(page.getByTestId('missoes')).toContainText('Complemento do caixa geral')
    await expect(page.getByRole('heading', { level: 2, name: 'Ofertas da EBD a confirmar' })).toBeVisible()
    await axe()
    await capturar('06-financeiro-resumo')
  })

  test('saída com comprovante, download e estorno', async ({ page, entrar, axe, capturar }) => {
    const descricao = `Conta de água do templo${marca()}`
    await entrar('Tesouraria')
    await page.goto('/financeiro')
    await page.getByRole('link', { name: 'Nova saída' }).click()
    await expect(titulo(page, 'Novo lançamento')).toBeVisible()
    await expect(page.getByRole('radio', { name: 'Saída' })).toBeChecked()
    await page.getByRole('button', { name: 'Salvar lançamento' }).click()
    await expect(page.getByLabel(/^Valor/)).toBeFocused()

    await page.getByLabel(/^Valor/).fill('187,40')
    await expect(page.getByLabel(/^Fundo/)).toHaveValue(FUNDO_GERAL)
    await page.getByLabel(/^Categoria/).fill('Água e energia')
    await page.getByLabel(/^Descrição/).fill(descricao)
    await page
      .getByLabel(/^Comprovante/)
      .setInputFiles({ name: 'comprovante.pdf', mimeType: 'application/pdf', buffer: PDF })
    await axe()
    await capturar('06-financeiro-form')
    await page.getByRole('button', { name: 'Salvar lançamento' }).click()

    await expect(titulo(page, 'Lançamentos')).toBeVisible()
    const original = item(page, descricao).filter({ hasNotText: 'Estorno' })
    await expect(original).toContainText('R$ 187,40')
    await expect(original.getByRole('button', { name: /Editar|Excluir/ })).toHaveCount(0)

    const baixando = page.waitForEvent('download')
    await page.getByRole('button', { name: `Baixar comprovante de ${descricao}` }).click()
    const arquivo = await (await baixando).path()
    expect(await readFile(arquivo)).toEqual(PDF)
    await axe()
    await capturar('06-financeiro-lancamentos')

    await page.getByRole('button', { name: `Estornar ${descricao}` }).click()
    const dialogo = page.getByRole('dialog', { name: 'Estornar lançamento' })
    await dialogo.getByRole('button', { name: 'Confirmar estorno' }).click()
    await expect(dialogo.getByLabel(/^Justificativa/)).toBeFocused()
    const justificativa = `Valor lançado em duplicidade${marca()}`
    await dialogo.getByLabel(/^Justificativa/).fill(justificativa)
    await axe()
    await capturar('06-financeiro-estorno')
    await dialogo.getByRole('button', { name: 'Confirmar estorno' }).click()

    await expect(dialogo).toBeHidden()
    await expect(item(page, justificativa)).toContainText('Estorno')
    await expect(item(page, descricao)).toContainText('Estornado')
    await expect(page.getByRole('button', { name: `Estornar ${descricao}` })).toHaveCount(0)
  })

  test('confirma a oferta da EBD uma única vez', async ({ page, entrar, axe, capturar }) => {
    const nome = `Turma da Oferta${marca()}`
    const classe = await page.request.post('/api/ebd/classes', {
      headers: HEADERS,
      data: { nome, faixa_etaria: 'Adultos', professor_id: PROFESSOR_ID },
    })
    expect(classe.status()).toBe(201)
    const id = (await classe.json()).id as string
    const chamada = await page.request.put(`/api/ebd/classes/${id}/chamadas/${hoje()}`, {
      headers: escrita(),
      data: { presencas: [], oferta_centavos: { valor: 4275, updated_at: new Date().toISOString() } },
    })
    expect(chamada.ok()).toBe(true)

    await entrar('Tesouraria')
    await page.goto('/financeiro')
    const verTodas = page.getByRole('button', { name: /^Ver todas as / })
    await expect(page.getByTestId('oferta').first()).toBeVisible()
    if (await verTodas.isVisible()) await verTodas.click()
    const oferta = page.getByTestId('oferta').filter({ hasText: nome })
    await expect(oferta).toContainText('R$ 42,75')
    await oferta.getByRole('button').click()
    const dialogo = page.getByRole('dialog', { name: 'Confirmar oferta' })
    await expect(dialogo).toContainText(nome)
    await axe()
    await capturar('06-financeiro-oferta')
    await dialogo.getByRole('button', { name: 'Sim, recebi' }).click()

    await expect(page.getByTestId('anuncio-polite')).toContainText('confirmada')
    await expect(oferta).toHaveCount(0)
    await page.goto('/financeiro/lancamentos')
    await expect(item(page, nome)).toContainText('Oferta da EBD')
    await expect(item(page, nome)).toHaveCount(1)
    await desativarClasse(page, id, nome)
  })

  test('sem rede as ações ficam bloqueadas e nada vai para a fila', async ({
    page,
    context,
    entrar,
    axe,
    capturar,
  }) => {
    await entrar('Tesouraria')
    await page.goto('/financeiro/novo?tipo=ENTRADA')
    await expect(page.getByLabel(/^Valor/)).toBeVisible()
    await context.setOffline(true)
    await expect(page.getByTestId('financeiro-offline')).toBeVisible()
    await expect(page.getByRole('button', { name: 'Salvar lançamento' })).toBeDisabled()
    await page.getByLabel(/^Valor/).press('Enter')
    expect((await lerArmazenamento(page)).outbox).toEqual([])
    await axe()
    await capturar('06-financeiro-offline')
    await context.setOffline(false)
    await expect(page.getByRole('button', { name: 'Salvar lançamento' })).toBeEnabled()
  })
})

async function desativarClasse(page: Page, id: string, nome: string) {
  await page.request.put(`/api/ebd/classes/${id}`, {
    headers: HEADERS,
    data: { nome, professor_id: PROFESSOR_ID, ativa: false },
  })
}

test.describe('financeiro: compromissos, balancete e fechamento', () => {
  test('cadastra e desativa um compromisso missionário', async ({ page, entrar, axe, capturar }) => {
    const nome = `Projeto Exemplo Litoral${marca()}`
    await entrar('Tesouraria')
    await page.goto('/financeiro/compromissos')
    await expect(titulo(page, 'Compromissos missionários')).toBeVisible()
    await expect(page.getByTestId('compromisso').filter({ hasText: 'Missionário Exemplo Norte' })).toBeVisible()

    await page.getByRole('button', { name: 'Novo compromisso' }).click()
    const dialogo = page.getByRole('dialog')
    await dialogo.getByRole('button', { name: 'Salvar' }).click()
    await expect(dialogo.getByLabel(/^Missionário ou projeto/)).toBeFocused()
    await dialogo.getByLabel(/^Missionário ou projeto/).fill(nome)
    await dialogo.getByLabel(/^Campo missionário/).fill('Campo Exemplo do Litoral')
    await dialogo.getByLabel(/^Valor mensal/).fill('350,00')
    await axe()
    await dialogo.getByRole('button', { name: 'Salvar' }).click()
    const cartao = page.getByTestId('compromisso').filter({ hasText: nome })
    await expect(cartao).toContainText('R$ 350,00 por mês')

    await page.getByRole('button', { name: `Editar compromisso de ${nome}` }).click()
    await dialogo.getByLabel('Compromisso ativo').uncheck()
    await dialogo.getByRole('button', { name: 'Salvar' }).click()
    await expect(cartao).toContainText('Inativo')
    await axe()
    await capturar('06-financeiro-compromissos')
  })

  test('balancete imprimível sem menu nem controles', async ({ page, entrar, axe, capturar }, testInfo) => {
    await entrar('Tesouraria')
    await page.goto('/financeiro/balancete')
    await expect(titulo(page, /^Balancete de /)).toBeVisible()
    const fundos = page.viewportSize()!.width < 640
      ? page.getByTestId('fundos-celular')
      : page.getByRole('table', { name: 'Movimento por fundo' })
    await expect(fundos).toContainText('Fundo de Missões')
    await expect(page.getByTestId('saldo-final')).toContainText('R$')
    await axe()
    await capturar('06-financeiro-balancete')

    await page.emulateMedia({ media: 'print' })
    await expect(page.getByRole('button', { name: 'Imprimir ou salvar PDF' })).toBeHidden()
    await expect(page.getByRole('navigation')).toHaveCount(0)
    await expect(titulo(page, /^Balancete de /)).toBeVisible()
    // A4 a 96 dpi, descontadas as margens de 14 mm.
    await page.setViewportSize({ width: 688, height: 1017 })
    const largura = await page.evaluate(() => document.documentElement.scrollWidth)
    expect(largura, 'cabe na largura do papel').toBeLessThanOrEqual(688)
    const tabela = await page.getByRole('table', { name: 'Movimento por fundo' }).boundingBox()
    expect(tabela!.x + tabela!.width, 'nenhuma coluna cortada').toBeLessThanOrEqual(688)
    await page.screenshot({
      path: `../docs/11.0.0/evidencias/06-financeiro-balancete-a4-${testInfo.project.name}.png`,
      fullPage: true,
      scale: 'css',
    })
    const pdf = await page.pdf({ format: 'A4', printBackground: true })
    expect(pdf.subarray(0, 5).toString()).toBe('%PDF-')
  })

  test('fecha um mês antigo e bloqueia novos lançamentos nele', async ({ page, entrar, axe, capturar }) => {
    // Fechamento não tem reabertura: sorteia um mês antigo ainda aberto.
    const { items } = (await (
      await page.request.get('/api/financeiro/fechamentos', { headers: HEADERS })
    ).json()) as { items: { competencia: string }[] }
    const fechados = new Set(items.map((f) => f.competencia))
    const antigos = Array.from({ length: 240 }, (_, i) => `${2000 + Math.floor(i / 12)}-${String((i % 12) + 1).padStart(2, '0')}`)
    const livres = antigos.filter((m) => !fechados.has(m))
    // Com o banco limpo, o mês anterior: a captura mostra uma data plausível.
    const mes = LIMPO ? mesAnterior(1) : livres[Math.floor(Math.random() * livres.length)]!
    expect((await postar(page, mes, 'Ofertas do culto da noite')).status()).toBe(201)

    await entrar('Tesouraria')
    await page.goto('/financeiro/balancete')
    await page.getByLabel('Mês').fill(mes)
    const [ano, numero] = mes.split('-')
    const extenso = new Intl.DateTimeFormat('pt-BR', { month: 'long', timeZone: 'UTC' }).format(
      new Date(Date.UTC(Number(ano), Number(numero) - 1, 15)),
    )
    await expect(titulo(page, `Balancete de ${extenso} de ${ano}`)).toBeVisible()
    await expect(page.getByTestId('situacao')).toContainText('Mês em aberto')
    await page.getByRole('button', { name: 'Fechar mês' }).click()
    const dialogo = page.getByRole('dialog', { name: /^Fechar / })
    await expect(dialogo).toContainText('Não há reabertura')
    await axe()
    await capturar('06-financeiro-fechamento')
    await dialogo.getByRole('button', { name: 'Fechar definitivamente' }).click()

    await expect(page.getByTestId('situacao')).toContainText('Fechado por Exemplo 3')
    await expect(page.getByRole('button', { name: 'Fechar mês' })).toHaveCount(0)
    const recusado = await postar(page, mes, 'Entrada fictícia depois do fechamento')
    expect(recusado.status()).toBe(409)
    expect(await recusado.text()).toContain('ERR_COMPETENCIA_FECHADA')
  })

  test('secretaria vê totais sem lançar', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.goto('/financeiro')
    await expect(page.getByTestId('total-entradas')).toContainText('R$')
    await expect(page.getByRole('link', { name: 'Nova entrada' })).toHaveCount(0)
    await expect(page.getByRole('heading', { name: 'Ofertas da EBD a confirmar' })).toHaveCount(0)
    await axe()
    await capturar('06-financeiro-secretaria')
    await page.goto('/financeiro/novo')
    await expect(page).toHaveURL(/\/acesso-negado$/)
  })

  test('membro não acessa o financeiro', async ({ page, entrar }) => {
    await entrar('Membro')
    await page.goto('/financeiro')
    await expect(page).toHaveURL(/\/acesso-negado$/)
  })
})

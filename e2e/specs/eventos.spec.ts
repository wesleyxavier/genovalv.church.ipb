import type { Page } from '@playwright/test'
import { expect, marca, test } from '../fixtures/test'

/** Data civil da igreja daqui a `dias`, como no `seed-demo`. */
function daqui(dias: number): string {
  const hoje = new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' }).format(new Date())
  return new Date(Date.parse(`${hoje}T12:00:00Z`) + dias * 86_400_000).toISOString().slice(0, 10)
}

/** Perto do fim do mês, o evento do seed cai no mês seguinte. */
async function irParaOMesDe(page: Page, data: string) {
  if (data.slice(0, 7) !== daqui(0).slice(0, 7)) await page.getByRole('button', { name: 'Próximo mês' }).click()
}

test.describe('eventos', () => {
  test('membro vê a agenda, inscreve-se e cancela a inscrição', async ({ page, entrar, abrirMenu, axe, capturar }) => {
    await entrar('Membro')
    const menu = await abrirMenu()
    await menu.getByRole('link', { name: 'Eventos' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Eventos' })).toBeVisible()
    const culto = daqui(3)
    await irParaOMesDe(page, culto)
    await expect(page.getByRole('link', { name: /Culto de Oração/ })).toBeVisible()
    await expect(page.getByText('Reunião de Planejamento')).toHaveCount(0)
    await expect(page.getByRole('link', { name: 'Novo evento' })).toHaveCount(0)

    // Escolher um dia filtra a lista abaixo do calendário.
    const dia = new RegExp(`^${Number(culto.slice(8))} de .*, com evento`)
    await page.getByRole('button', { name: dia }).click()
    await expect(page.getByRole('button', { name: dia })).toHaveAttribute('aria-pressed', 'true')
    await axe()
    await capturar('04-eventos-calendario')

    await page.getByRole('button', { name: 'Lista', exact: true }).click()
    await expect(page.getByRole('table')).toHaveCount(0)
    await expect(page.getByRole('link', { name: /Ensaio do Coral/ })).toContainText('Cancelado')
    await axe()
    await capturar('04-eventos-lista')

    await page.getByRole('link', { name: /Culto de Oração/ }).click()
    await axe()
    await capturar('04-eventos-detalhe')
    await page.getByRole('button', { name: 'Inscrever-se' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Inscrição confirmada.')
    await expect(page.getByText('Sua inscrição está confirmada.')).toBeVisible()

    await page.goto('/eventos/inscricoes')
    await expect(page.getByRole('heading', { level: 1, name: 'Minhas Inscrições' })).toBeVisible()
    await expect(page.getByRole('heading', { name: 'Conferência de Jovens' })).toBeVisible()
    await expect(page.getByRole('heading', { name: 'Culto de Oração' })).toBeVisible()
    await axe()
    await capturar('04-eventos-inscricoes')

    await page.getByRole('link', { name: 'Ver detalhes' }).first().click()
    await page.getByRole('button', { name: 'Cancelar inscrição' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Inscrição cancelada.')
    await expect(page.getByRole('button', { name: 'Inscrever-se' })).toBeVisible()
  })

  test('secretaria cria, edita e cancela um evento', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.goto('/eventos')
    await page.getByRole('link', { name: 'Novo evento' }).click()
    const titulo = `Encontro de Casais${marca()}`
    const data = daqui(1)
    const preencher = async (termino: string) => {
      await page.getByLabel(/^Título/).fill(titulo)
      await page.getByLabel(/^Data de início/).fill(data)
      await page.getByLabel(/^Hora de início/).fill('19:00')
      await page.getByLabel(/^Hora de término/).fill(termino)
      await page.getByLabel('Local').fill('Salão Social')
      await page.getByLabel('Responsável').fill('Equipe Exemplo')
      await page.getByLabel('Descrição').fill('Uma noite de comunhão para os casais.')
    }
    await preencher('18:00')
    await page.getByRole('button', { name: 'Publicar' }).click()
    await expect(page.getByText('O término não pode ser antes do início.')).toBeVisible()
    // Os erros ficam até o próximo envio: a evidência parte de um formulário limpo.
    await page.reload()
    await preencher('22:00')
    await axe()
    await capturar('04-eventos-novo')

    await page.getByRole('button', { name: 'Publicar' }).click()
    await expect(page.getByRole('heading', { level: 1, name: titulo })).toBeVisible()
    await expect(page.getByText('19h00 – 22h00')).toBeVisible()
    await expect(page.getByText('Publicado', { exact: true })).toBeVisible()

    await page.getByRole('link', { name: 'Editar' }).click()
    await expect(page.getByLabel(/^Data de início/)).toHaveValue(data)
    await page.getByLabel('Local').fill('Templo Principal')
    await axe()
    await capturar('04-eventos-editar')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByText('Templo Principal')).toBeVisible()
    await axe()
    await capturar('04-eventos-detalhe-gestao')

    await page.getByRole('button', { name: 'Cancelar evento' }).click()
    await page.getByRole('dialog').getByRole('button', { name: 'Cancelar evento' }).click()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Evento cancelado.')
    await expect(page.getByText('Cancelado', { exact: true })).toBeVisible()
    await expect(page.getByText('Este evento não recebe inscrições.')).toBeVisible()
    await expect(page.getByRole('link', { name: 'Editar' })).toHaveCount(0)
  })
})

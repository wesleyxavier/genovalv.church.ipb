import { readFile } from 'node:fs/promises'
import type { Page } from '@playwright/test'
import { type Celula, csv, xlsx } from '../fixtures/planilhas'
import { ADMIN_ID, expect, LIMPO, mesAnterior, test } from '../fixtures/test'

// O banco persiste entre execuções: CPFs, nomes e competências são inéditos a cada vez.
const HEADERS = { 'x-dev-user-id': ADMIN_ID }
const XLSX = 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
/** CPF sintético do usuário fictício da Secretaria (seed). */
const CPF_DO_SEED = cpf(2)
const CABECALHO = ['nome_completo', 'cpf', 'email', 'vinculo', 'consentimento_em', 'perfil']

function cpf(n: number): string {
  const digitos = `000${String(n).padStart(6, '0')}`.split('').map(Number)
  for (const tamanho of [9, 10]) {
    const soma = digitos.slice(0, tamanho).reduce((acc, d, i) => acc + d * (tamanho + 1 - i), 0)
    digitos.push(((soma * 10) % 11) % 10)
  }
  return digitos.join('')
}

const sorteio = () => (LIMPO ? 500 : Math.floor(Math.random() * 800_000) + 100_000)
const titulo = (page: Page) => page.getByRole('heading', { level: 1, name: 'Importação' })
const campoArquivo = (page: Page) => page.getByLabel('Arquivo CSV ou XLSX')
const proximo = (page: Page) => page.getByRole('button', { name: 'Próximo' })

async function escolher(page: Page, name: string, buffer: Buffer, mimeType = 'text/csv') {
  await campoArquivo(page).setInputFiles({ name, mimeType, buffer })
  await proximo(page).click()
}

/** Meses sem saldo inicial, anteriores aos usados pelo teste de fechamento. */
async function mesesLivres(page: Page, quantidade: number): Promise<string[]> {
  if (LIMPO) return Array.from({ length: quantidade }, (_, i) => mesAnterior(i + 1))
  const livres: string[] = []
  while (livres.length < quantidade) {
    const mes = `${1950 + Math.floor(Math.random() * 50)}-${String(1 + Math.floor(Math.random() * 12)).padStart(2, '0')}`
    const res = await page.request.get(`/api/financeiro/lancamentos?competencia=${mes}&page_size=1`, { headers: HEADERS })
    if ((await res.json()).total === 0 && !livres.includes(mes)) livres.push(mes)
  }
  return livres
}

test.describe('importação de legado', () => {
  test('membros por CSV: erros do arquivo, conferência e conclusão', async ({ page, entrar, abrirMenu, axe, capturar }) => {
    const n = sorteio()
    await entrar('Secretaria')
    await (await abrirMenu()).getByRole('link', { name: 'Importação' }).click()
    await expect(titulo(page)).toBeVisible()
    // A Secretaria importa somente membros: não há escolha de tipo.
    await expect(page.getByRole('radio')).toHaveCount(0)

    const baixando = page.waitForEvent('download')
    await page.getByRole('link', { name: 'Baixar modelo de membros (CSV)' }).click()
    const modelo = await readFile(await (await baixando).path(), 'utf8')
    expect(modelo).toContain('nome_completo;nome_exibicao;cpf')
    expect(modelo).toContain('pessoa501@example.com')

    await proximo(page).click()
    await expect(page.getByRole('alert')).toHaveText('Escolha um arquivo.')
    await escolher(page, 'membros.txt', Buffer.from('x'), 'text/plain')
    await expect(page.getByRole('alert')).toHaveText('Envie um arquivo .csv ou .xlsx.')
    await escolher(page, 'vazio.csv', Buffer.alloc(0))
    await expect(page.getByRole('alert')).toContainText('O arquivo está vazio')
    await escolher(page, 'errado.csv', csv([['nome', 'x'], ['a', 'b']]))
    await expect(page.getByRole('alert')).toContainText('Faltam colunas no cabeçalho: nome_completo, consentimento_em')
    await escolher(page, 'quebrado.xlsx', Buffer.from('nao e um zip'), XLSX)
    await expect(page.getByRole('alert')).toContainText('Não foi possível ler o arquivo')
    await axe()
    await capturar('07-importacao-arquivo')

    const envios: string[] = []
    page.on('request', (r) => r.url().endsWith('/api/importacao/lote') && envios.push(r.url()))
    const linhas: Celula[][] = [
      CABECALHO,
      [`Pessoa Importada ${n} Um`, cpf(n), `importada${n}@example.com`, 'MEMBRO', '15/01/2024', 'Admin'],
      [`Pessoa Importada ${n} Dois`, '', '', 'CONGREGADO', '2024-02-20', ''],
      [`Pessoa Importada ${n} Repetida`, CPF_DO_SEED, '', '', '2024-02-20', ''],
      [`Pessoa Importada ${n} Sem Termo`, '', '', '', '', ''],
      [`Pessoa Importada ${n} CPF Errado`, '000.000.000-01', '', '', '2024-02-20', ''],
    ]
    await escolher(page, 'membros.csv', csv(linhas))
    await expect(page.getByRole('heading', { level: 2, name: 'Conferência' })).toBeFocused()
    await expect(page.getByTestId('validas')).toContainText('3')
    await expect(page.getByTestId('rejeitadas')).toContainText('2')
    await expect(page.getByText('Linha 5 ·')).toBeVisible()
    await expect(page.getByText('consentimento_em: O consentimento LGPD é obrigatório.')).toBeVisible()
    await expect(page.getByText('cpf: CPF inválido.')).toBeVisible()
    expect(envios, 'nada é enviado antes da confirmação').toEqual([])
    await axe()
    await capturar('07-importacao-conferencia')

    await page.getByRole('button', { name: 'Importar linhas válidas (3)' }).click()
    await expect(page.locator('#conteudo').getByText('Importação concluída. Incluídos: 2. Ignorados: 1.')).toBeVisible()
    await expect(page.getByTestId('incluidos')).toContainText('2')
    await expect(page.getByTestId('ignorados')).toContainText('1')
    await axe()
    await capturar('07-importacao-concluido')

    const busca = await page.request.get(`/api/membros?q=${encodeURIComponent(`Importada ${n}`)}`, { headers: HEADERS })
    const { items } = (await busca.json()) as { items: { perfil: string; nome_completo: string }[] }
    expect(items.map((m) => m.perfil)).toEqual(['Membro', 'Membro'])
  })

  // O Service Worker assume a página em momento variável e a requisição escapa de `page.route`.
  test.describe('falha de rede simulada', () => {
    test.use({ serviceWorkers: 'block' })

    test('membros por XLSX em dois lotes: falha no meio e retomada sem duplicar', async ({ page, entrar, axe, capturar }) => {
      const n = sorteio()
      const linhas: Celula[][] = [
        CABECALHO,
        ...Array.from({ length: 55 }, (_, i) => [`Pessoa Importada ${n} ${i + 1}`, '', '', 'MEMBRO', '2024-03-10', '']),
      ]
      await entrar('Administrador')
      await page.goto('/importacao')
      await expect(page.getByRole('radio', { name: 'Membros' })).toBeChecked()

      let envios = 0
      await page.route('**/api/importacao/lote', (route) => (++envios === 2 ? route.abort() : route.continue()))
      await escolher(page, 'membros.xlsx', xlsx(linhas), XLSX)
      await expect(page.getByTestId('validas')).toContainText('55')
      await expect(page.getByText('e mais 50 linhas')).toBeVisible()
      await page.getByRole('button', { name: 'Importar linhas válidas (55)' }).click()

      await expect(page.getByRole('alert')).toContainText('A importação parou.')
      await expect(page.getByRole('alert')).toContainText('Já gravadas: linhas 2 a 51.')
      await expect(page.getByTestId('progresso')).toHaveText('Lote 1 de 2 enviado.')
      await axe()
      await capturar('07-importacao-interrompida')

      await page.getByRole('button', { name: 'Retomar envio' }).click()
      await expect(page.locator('#conteudo').getByText('Importação concluída. Incluídos: 55. Ignorados: 0.')).toBeVisible()
      const busca = await page.request.get(`/api/membros?q=${encodeURIComponent(`Importada ${n}`)}`, { headers: HEADERS })
      expect((await busca.json()).total).toBe(55)
    })
  })

  test('saldos por XLSX e saldo repetido recusado', async ({ page, entrar, axe, capturar }) => {
    const [um, dois, tres] = await mesesLivres(page, 3)
    const cabecalho = ['fundo', 'competencia', 'valor', 'descricao']
    await entrar('Tesouraria')
    await page.goto('/importacao')
    await expect(page.getByRole('link', { name: 'Baixar modelo de saldos iniciais (CSV)' })).toBeVisible()

    await escolher(
      page,
      'saldos.xlsx',
      xlsx([cabecalho, ['GERAL', um!, 1500.5, 'Saldo fictício do sistema anterior'], ['MISSOES', dois!, '320,00', '']]),
      XLSX,
    )
    await expect(page.getByTestId('validas')).toContainText('2')
    await page.getByRole('button', { name: 'Importar linhas válidas (2)' }).click()
    await expect(page.locator('#conteudo').getByText('Importação concluída. Incluídos: 2. Ignorados: 0.')).toBeVisible()

    const res = await page.request.get(`/api/financeiro/lancamentos?competencia=${um}`, { headers: HEADERS })
    expect((await res.json()).items).toMatchObject([{ categoria: 'SALDO_INICIAL', valor_centavos: 150050 }])

    await page.getByRole('button', { name: 'Nova importação' }).click()
    await escolher(page, 'saldos.csv', csv([cabecalho, ['GERAL', tres!, '10,00', ''], ['GERAL', um!, '20,00', '']]))
    await page.getByRole('button', { name: 'Importar linhas válidas (2)' }).click()
    await expect(page.getByRole('alert')).toContainText('Já existe saldo inicial para o fundo e o mês da linha 3.')
    await expect(page.getByRole('alert')).toContainText('Nenhuma linha foi gravada.')
    await axe()
    await capturar('07-importacao-saldo-repetido')
    const intacto = await page.request.get(`/api/financeiro/lancamentos?competencia=${tres}`, { headers: HEADERS })
    expect((await intacto.json()).total).toBe(0)
  })

  test('sem rede o envio fica bloqueado', async ({ page, context, entrar }) => {
    await entrar('Secretaria')
    await page.goto('/importacao')
    await expect(titulo(page)).toBeVisible()
    await context.setOffline(true)
    await expect(page.getByText('A importação precisa de internet.')).toBeVisible()
    await expect(proximo(page)).toBeDisabled()
    await context.setOffline(false)
  })

  test('membro não acessa a importação', async ({ page, entrar }) => {
    await entrar('Membro')
    await page.goto('/importacao')
    await expect(page).toHaveURL(/\/acesso-negado$/)
  })
})

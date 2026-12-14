import type { Page } from '@playwright/test'
import { ADMIN_ID, expect, test } from '../fixtures/test'

/** Usuário fictício "Professor da EBD" do seed (Pessoa Exemplo 4). */
const PROFESSOR_ID = '01930000-0000-7000-8000-000000000104'
const ADULTOS = '01930000-0000-7000-8000-000000000301'
const membro = (n: number) => `01930000-0000-7000-8000-0000000002${n}`
const ALUNOS = [10, 12, 13, 14].map(membro)
const HEADERS = { 'x-dev-user-id': ADMIN_ID }

const sufixo = () => String(Math.floor(Math.random() * 9_000) + 1_000)
const hoje = () => new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' }).format(new Date())
const titulo = (page: Page, nome: string | RegExp) => page.getByRole('heading', { level: 1, name: nome })
const aluno = (page: Page, n: number) => page.getByRole('switch', { name: `Pessoa Exemplo ${n}`, exact: true })

// Turmas criadas pelos testes são desativadas ao final, para não acumular na tela.
const criadas: { id: string; nome: string }[] = []
test.afterEach(async ({ request }) => {
  for (const { id, nome } of criadas.splice(0)) {
    await request.put(`/api/ebd/classes/${id}`, {
      headers: HEADERS,
      data: { nome, professor_id: PROFESSOR_ID, ativa: false },
    })
  }
})

/** Turma nova do Professor da EBD com quatro alunos, criada pela API. */
async function criarTurma(page: Page, base: string) {
  const nome = `${base} ${sufixo()}`
  const resposta = await page.request.post('/api/ebd/classes', {
    headers: HEADERS,
    data: { nome, faixa_etaria: 'Adultos', professor_id: PROFESSOR_ID },
  })
  expect(resposta.status()).toBe(201)
  const id = (await resposta.json()).id as string
  criadas.push({ id, nome })
  for (const membroId of ALUNOS) {
    const matricula = await page.request.put(`/api/ebd/classes/${id}/matriculas/${membroId}`, { headers: HEADERS })
    expect(matricula.status()).toBe(204)
  }
  return { id, nome }
}

async function noServidor(page: Page, classeId: string) {
  const chamada = await (
    await page.request.get(`/api/ebd/classes/${classeId}/chamadas/${hoje()}`, { headers: HEADERS })
  ).json()
  const historico = await (
    await page.request.get(`/api/ebd/classes/${classeId}/chamadas`, { headers: HEADERS })
  ).json()
  return {
    total: historico.total as number,
    presentes: chamada.presencas.filter((p: { presente: boolean }) => p.presente).length as number,
    visitantes: chamada.visitantes_qtd.valor as number,
    oferta: chamada.oferta_centavos.valor as number,
    status: chamada.oferta_status as string | null,
  }
}

/** Espera o Service Worker assumir a página e o pacote offline chegar ao IndexedDB. */
async function prontoParaOffline(page: Page) {
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready
    if (!navigator.serviceWorker.controller) {
      await new Promise((resolve) => navigator.serviceWorker.addEventListener('controllerchange', resolve))
    }
  })
  await expect
    .poll(async () => (await lerArmazenamento(page)).cache.some((r) => r.id.startsWith('ebd.pacote:')))
    .toBe(true)
}

/** Conteúdo bruto do IndexedDB, com os bytes cifrados lidos como texto. */
function lerArmazenamento(page: Page) {
  return page.evaluate(async () => {
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open('genova')
      request.onsuccess = () => resolve(request.result)
      request.onerror = () => reject(request.error)
    })
    const ler = (store: string) =>
      new Promise<Record<string, unknown>[]>((resolve) => {
        const request = db.transaction(store).objectStore(store).getAll()
        request.onsuccess = () => resolve(request.result)
      })
    const cache = await ler('cache')
    const outbox = await ler('outbox')
    db.close()
    const texto = (registro: unknown) =>
      JSON.stringify(registro, (_, v) => (v instanceof ArrayBuffer ? new TextDecoder().decode(v) : v))
    return {
      cache: cache.map((r) => ({ id: String(r.id), texto: texto(r) })),
      outbox: outbox.map((r) => ({ id: String(r.id), status: String(r.status), texto: texto(r) })),
    }
  })
}

test.describe('ebd: classes e matrículas', () => {
  test('cards das classes e turma com histórico', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await page.goto('/ebd')
    await expect(titulo(page, 'EBD')).toBeVisible()
    for (const nome of ['Adultos', 'Jovens', 'Crianças']) {
      await expect(page.getByRole('heading', { level: 2, name: nome, exact: true })).toBeVisible()
    }
    await expect(page.getByRole('link', { name: 'Fazer chamada da classe Adultos' })).toBeVisible()
    await axe()
    await capturar('03-ebd-classes')

    await page.getByRole('link', { name: 'Ver turma Adultos' }).click()
    await expect(titulo(page, 'Adultos')).toBeVisible()
    await expect(page.getByRole('list', { name: 'Alunos matriculados' })).toContainText('Pessoa Exemplo 10')
    await axe()
    await capturar('03-ebd-turma')
  })

  test('criar classe, matricular e remover aluno', async ({ page, entrar, axe, capturar }) => {
    await entrar('Secretaria')
    await page.goto('/ebd')
    await page.getByRole('link', { name: 'Nova Classe' }).click()
    await expect(titulo(page, 'Nova classe')).toBeFocused()
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(page.getByLabel(/^Nome da classe/)).toBeFocused()

    const nome = `Novos Membros ${sufixo()}`
    await page.getByLabel(/^Nome da classe/).fill(nome)
    await page.getByLabel(/^Faixa etária/).fill('Todas as idades')
    await page.getByLabel(/^Professor/).selectOption(PROFESSOR_ID)
    await axe()
    await capturar('03-ebd-formulario')
    await page.getByRole('button', { name: 'Salvar' }).click()
    await expect(titulo(page, nome)).toBeVisible()
    criadas.push({ id: page.url().split('/').at(-1)!, nome })

    await page.getByLabel('Adicionar aluno').fill('Exemplo 15')
    await page.getByRole('button', { name: 'Matricular Pessoa Exemplo 15' }).click()
    const lista = page.getByRole('list', { name: 'Alunos matriculados' })
    await expect(lista).toContainText('Pessoa Exemplo 15')
    await expect(page.getByText('1 aluno', { exact: false })).toBeVisible()
    await axe()

    await page.getByRole('button', { name: 'Remover Pessoa Exemplo 15 da classe' }).click()
    await page.getByRole('dialog', { name: 'Remover da classe' }).getByRole('button', { name: 'Remover' }).click()
    await expect(page.getByText('Nenhum aluno matriculado nesta classe.')).toBeVisible()
  })

  test('professor vê somente a própria turma e não gerencia', async ({ page, entrar }) => {
    await entrar('Professor da EBD')
    await page.goto('/ebd')
    await expect(page.getByRole('heading', { level: 2, name: 'Adultos', exact: true })).toBeVisible()
    await expect(page.getByRole('heading', { level: 2, name: 'Jovens', exact: true })).toHaveCount(0)
    await expect(page.getByRole('link', { name: 'Nova Classe' })).toHaveCount(0)
    await page.goto(`/ebd/${ADULTOS}`)
    await expect(titulo(page, 'Adultos')).toBeVisible()
    await expect(page.getByLabel('Adicionar aluno')).toHaveCount(0)
    await page.goto('/ebd/nova')
    await expect(page).toHaveURL(/\/acesso-negado$/)
  })
})

test.describe('ebd: chamada', () => {
  test('chamada on-line com alvos grandes, totais e oferta pendente', async ({ page, entrar, axe, capturar }) => {
    const turma = await criarTurma(page, 'Adultos da Manhã')
    await entrar('Professor da EBD')
    await page.goto('/ebd')
    await page.getByRole('link', { name: `Fazer chamada da classe ${turma.nome}` }).click()
    await expect(titulo(page, 'Chamada da Classe')).toBeVisible()
    await expect(page.getByTestId('contagem')).toHaveText('0 de 4 presentes')

    const alvo = await aluno(page, 10).boundingBox()
    expect(alvo!.height).toBeGreaterThanOrEqual(64)
    for (const n of [10, 12, 13]) await aluno(page, n).click()
    await expect(aluno(page, 10)).toHaveAttribute('aria-checked', 'true')
    await expect(aluno(page, 14)).toHaveAttribute('aria-checked', 'false')
    await page.getByRole('button', { name: 'Aumentar Visitantes' }).click()
    await page.getByRole('button', { name: 'Aumentar Visitantes' }).click()
    await page.getByRole('button', { name: 'Aumentar Bíblias' }).click()
    await page.getByLabel('Oferta (R$)').fill('12,50')
    await expect(page.getByText('Alterações não salvas')).toBeVisible()
    await page.getByRole('button', { name: 'Salvar chamada' }).click()

    await expect(page.getByTestId('anuncio-polite')).toHaveText('Chamada salva e enviada.')
    await expect(page.getByText('Enviada', { exact: true })).toBeVisible()
    expect(await noServidor(page, turma.id)).toEqual({
      total: 1,
      presentes: 3,
      visitantes: 2,
      oferta: 1250,
      status: 'PENDENTE',
    })
    await axe()
    await capturar('03-ebd-chamada')

    await page.reload()
    await expect(page.getByTestId('contagem')).toHaveText('3 de 4 presentes')
    await expect(page.getByLabel('Oferta (R$)')).toHaveValue('12,50')

    await page.getByRole('button', { name: 'Marcar todos presentes' }).click()
    await page.getByRole('button', { name: 'Salvar chamada' }).click()
    await expect.poll(async () => (await noServidor(page, turma.id)).presentes).toBe(4)
    expect((await noServidor(page, turma.id)).total).toBe(1)
  })

  test('sem rede: salva cifrado, bloqueia a saída e sincroniza sem duplicar', async ({
    page,
    context,
    entrar,
    abrirMenu,
    axe,
    capturar,
  }) => {
    const turma = await criarTurma(page, 'Jovens Casais')
    await entrar('Professor da EBD')
    await prontoParaOffline(page)

    await context.setOffline(true)
    const menu = await abrirMenu()
    await menu.getByRole('link', { name: 'EBD' }).click()
    await expect(page.getByText('mostrando as turmas guardadas neste aparelho')).toBeVisible()
    await page.getByRole('link', { name: `Fazer chamada da classe ${turma.nome}` }).click()
    await expect(page.getByText('a chamada fica salva neste aparelho')).toBeVisible()
    await aluno(page, 10).click()
    await aluno(page, 14).click()
    await page.getByRole('button', { name: 'Aumentar Visitantes' }).click()
    await page.getByLabel('Oferta (R$)').fill('8')
    await page.getByRole('button', { name: 'Salvar chamada' }).click()

    await expect(page.getByTestId('anuncio-polite')).toContainText('salva neste aparelho')
    await expect(page.getByRole('region', { name: 'Envios pendentes' })).toContainText(turma.nome)
    await expect(page.getByTestId('contagem')).toHaveText('2 de 4 presentes')

    const armazenado = await lerArmazenamento(page)
    expect(armazenado.outbox.map((i) => i.status)).toEqual(['pendente'])
    const bruto = [...armazenado.cache, ...armazenado.outbox].map((r) => r.texto).join()
    for (const claro of ['Pessoa Exemplo', turma.nome, 'presente', 'visitantes', membro(10)]) {
      expect(bruto, `"${claro}" em texto claro`).not.toContain(claro)
    }
    await axe()
    await capturar('03-ebd-offline-pendente')

    await (await abrirMenu()).getByRole('button', { name: 'Sair' }).click()
    const bloqueio = page.getByRole('dialog', { name: 'Há envios pendentes' })
    await expect(bloqueio).toBeVisible()
    await page.keyboard.press('Escape')
    await expect(bloqueio).toBeHidden()

    // A resposta do primeiro envio se perde depois de o servidor gravar, e a nova tentativa
    // automática falha. O item continua na fila e o reenvio usa a mesma chave.
    const chaves: string[] = []
    await page.route('**/api/ebd/classes/*/chamadas/*', async (route) => {
      if (route.request().method() !== 'PUT') return route.continue()
      chaves.push(route.request().headers()['idempotency-key']!)
      if (chaves.length > 2) return route.continue()
      if (chaves.length === 1) await route.fetch()
      await route.abort()
    })
    await context.setOffline(false)
    await expect.poll(() => chaves.length).toBe(2)
    await expect(page.getByRole('region', { name: 'Envios pendentes' })).toBeVisible()
    await page.getByRole('button', { name: 'Enviar agora' }).click()

    await expect(page.getByRole('region', { name: 'Envios pendentes' })).toHaveCount(0)
    await expect(page.getByText('Enviada', { exact: true })).toBeVisible()
    expect(chaves).toHaveLength(3)
    expect(new Set(chaves).size).toBe(1)
    expect(await noServidor(page, turma.id)).toEqual({
      total: 1,
      presentes: 2,
      visitantes: 1,
      oferta: 800,
      status: 'PENDENTE',
    })
    expect((await lerArmazenamento(page)).outbox).toEqual([])
    await axe()
    await capturar('03-ebd-offline-sincronizado')
  })

  test('F5 sem rede bloqueia os dados e a reconexão envia a fila', async ({ page, context, entrar }) => {
    const turma = await criarTurma(page, 'Casais')
    await entrar('Professor da EBD')
    await prontoParaOffline(page)
    await page.goto(`/ebd/${turma.id}/chamada`)
    await expect(aluno(page, 10)).toBeVisible()

    await context.setOffline(true)
    await aluno(page, 12).click()
    await page.getByRole('button', { name: 'Salvar chamada' }).click()
    await expect(page.getByRole('region', { name: 'Envios pendentes' })).toBeVisible()
    await page.reload()
    await expect(titulo(page, 'Dados locais bloqueados')).toBeVisible()
    await expect(page.getByText('Pessoa Exemplo')).toHaveCount(0)

    await context.setOffline(false)
    await expect(titulo(page, 'Chamada da Classe')).toBeVisible()
    await expect.poll(async () => (await noServidor(page, turma.id)).presentes).toBe(1)
    await expect.poll(async () => (await lerArmazenamento(page)).outbox.length).toBe(0)
    expect((await noServidor(page, turma.id)).total).toBe(1)
  })

  test('envio recusado fica visível até ser descartado', async ({ page, context, entrar, axe, capturar }) => {
    const turma = await criarTurma(page, 'Discipulado')
    await entrar('Professor da EBD')
    await prontoParaOffline(page)
    await page.goto(`/ebd/${turma.id}/chamada`)
    await expect(aluno(page, 14)).toBeVisible()

    await context.setOffline(true)
    await aluno(page, 14).click()
    await page.getByRole('button', { name: 'Salvar chamada' }).click()
    await expect(page.getByRole('region', { name: 'Envios pendentes' })).toBeVisible()
    // Enquanto o aparelho está sem rede, a Secretaria remove o aluno da turma.
    const remocao = await page.request.delete(`/api/ebd/classes/${turma.id}/matriculas/${membro(14)}`, {
      headers: HEADERS,
    })
    expect(remocao.status()).toBe(204)
    await context.setOffline(false)

    const painel = page.getByRole('region', { name: 'Envios pendentes' })
    await expect(painel).toContainText('Falha no envio')
    await expect(painel).toContainText('não está mais matriculado')
    await axe()
    await capturar('03-ebd-envio-recusado')

    await painel.getByRole('button', { name: 'Descartar' }).click()
    await page.getByRole('dialog', { name: 'Descartar envio' }).getByRole('button', { name: 'Descartar' }).click()
    await expect(painel).toHaveCount(0)
    await expect(aluno(page, 14)).toHaveCount(0)
    expect((await noServidor(page, turma.id)).total).toBe(0)
  })

  test('folha de chamada em A4 sem menu nem controles', async ({ page, entrar, axe, capturar }, testInfo) => {
    await entrar('Professor da EBD')
    await page.goto(`/ebd/${ADULTOS}/folha`)
    await expect(titulo(page, 'Folha de chamada')).toBeVisible()
    await expect(page.getByRole('table')).toContainText('Pessoa Exemplo 10')
    await axe()
    await capturar('03-ebd-folha')

    await page.emulateMedia({ media: 'print' })
    await expect(page.getByRole('button', { name: 'Imprimir ou salvar em PDF' })).toBeHidden()
    await expect(page.getByRole('navigation')).toHaveCount(0)
    await expect(titulo(page, 'Folha de chamada')).toBeVisible()
    // A4 a 96 dpi, descontadas as margens de 14 mm.
    await page.setViewportSize({ width: 688, height: 1017 })
    const altura = await page.evaluate(() => document.documentElement.scrollHeight)
    expect(altura, 'cabe em uma página').toBeLessThanOrEqual(1017)
    await page.screenshot({
      path: `../docs/11.0.0/evidencias/03-ebd-folha-a4-${testInfo.project.name}.png`,
      scale: 'css',
    })
  })
})

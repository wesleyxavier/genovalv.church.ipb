import { ADMIN_ID, expect, type Perfil, test } from '../fixtures/test'

const MODULOS = ['Membros', 'Comunicados', 'Eventos', 'EBD', 'Escalas', 'Células', 'Financeiro', 'Importação']

const MENU: Record<Perfil, string[]> = {
  Administrador: ['Meu perfil', ...MODULOS, 'Usuários', 'Relatórios', 'Auditoria', 'Configurações'],
  Secretaria: ['Meu perfil', ...MODULOS, 'Relatórios', 'Configurações'],
  Tesouraria: ['Meu perfil', 'Membros', 'Comunicados', 'Eventos', 'Escalas', 'Financeiro', 'Importação', 'Relatórios', 'Configurações'],
  'Professor da EBD': ['Meu perfil', 'Membros', 'Comunicados', 'Eventos', 'EBD', 'Escalas', 'Configurações'],
  'Líder de célula': ['Meu perfil', 'Membros', 'Comunicados', 'Eventos', 'Escalas', 'Células', 'Configurações'],
  'Líder de ministério': ['Meu perfil', 'Membros', 'Comunicados', 'Eventos', 'Escalas', 'Configurações'],
  // O próprio cadastro fica em "Meu perfil".
  Membro: ['Meu perfil', 'Comunicados', 'Eventos', 'Escalas', 'Configurações'],
}

test.describe('plataforma', () => {
  test('saúde e cabeçalhos de segurança da API e da SPA', async ({ request }) => {
    const api = await request.get('/api/health')
    expect(api.status()).toBe(200)
    for (const resposta of [api, await request.get('/')]) {
      const headers = resposta.headers()
      expect(headers['content-security-policy']).toContain("frame-ancestors 'none'")
      expect(headers['content-security-policy']).not.toContain('unsafe-eval')
      expect(headers['x-content-type-options']).toBe('nosniff')
      expect(headers['x-frame-options']).toBe('DENY')
    }
    expect((await request.get('/manifest.webmanifest')).ok()).toBe(true)
    expect((await request.get('/sw.js')).ok()).toBe(true)
  })
})

test.describe('acesso', () => {
  test('tela de acesso, skip link e entrada', async ({ page, axe, capturar }) => {
    await page.goto('/')
    await expect(page).toHaveURL(/\/acesso$/)
    await expect(page).toHaveTitle('Acesse sua conta · Genova Church')
    await expect(page.getByRole('button', { name: /^Entrar como/ })).toHaveCount(7)

    await page.keyboard.press('Tab')
    const pular = page.getByRole('link', { name: 'Pular para o conteúdo principal' })
    await expect(pular).toBeFocused()
    await pular.press('Enter')
    await expect(page.locator('main')).toBeFocused()

    await axe()
    await capturar('01-fundacao-acesso')

    await page.getByRole('button', { name: /^Entrar como .* Administrador$/ }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Olá, Exemplo 1!' })).toBeFocused()
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Acesso liberado para Exemplo 1.')
    await expect(page).toHaveTitle('Início · Genova Church')
  })

  test('rota protegida volta ao destino depois do acesso', async ({ page }) => {
    await page.goto('/escalas')
    await expect(page).toHaveURL(/\/acesso\?destino=/)
    await page.getByRole('button', { name: /^Entrar como .* Membro$/ }).click()
    await expect(page).toHaveURL(/\/escalas$/)
  })

  test('sair encerra a sessão e apaga o usuário local', async ({ page, entrar, abrirMenu }) => {
    await entrar()
    const menu = await abrirMenu()
    await menu.getByRole('button', { name: 'Sair' }).click()
    await expect(page).toHaveURL(/\/acesso$/)
    await expect(page.getByTestId('anuncio-polite')).toHaveText('Você saiu do sistema.')
    await page.goto('/')
    await expect(page).toHaveURL(/\/acesso$/)
  })

  test('sair é bloqueado com envio pendente', async ({ page, entrar, abrirMenu, axe, capturar }) => {
    await entrar()
    // Item recusado pelo servidor permanece na Outbox e impede a saída.
    await page.evaluate(async (userId) => {
      const db = await new Promise<IDBDatabase>((resolve, reject) => {
        const request = indexedDB.open('genova')
        request.onsuccess = () => resolve(request.result)
        request.onerror = () => reject(request.error)
      })
      await new Promise<void>((resolve) => {
        const transaction = db.transaction('outbox', 'readwrite')
        transaction.objectStore('outbox').put({
          id: '01930000-0000-7000-8000-00000000ffff',
          userId,
          type: 'teste',
          status: 'falhou',
          createdAt: '2026-12-14T00:00:00Z',
          payload: { iv: new Uint8Array(12), data: new ArrayBuffer(16) },
        })
        transaction.oncomplete = () => resolve()
      })
      db.close()
    }, ADMIN_ID)

    const menu = await abrirMenu()
    await menu.getByRole('button', { name: 'Sair' }).click()
    const dialogo = page.getByRole('dialog', { name: 'Há envios pendentes' })
    await expect(dialogo).toBeVisible()
    await expect(page.getByTestId('anuncio-assertive')).toContainText('Itens ainda não sincronizados: 1')
    await axe()
    await capturar('01-fundacao-logout-bloqueado')

    await page.keyboard.press('Escape')
    await expect(dialogo).toBeHidden()
    await expect(page.getByRole('heading', { level: 1, name: 'Olá, Exemplo 1!' })).toBeVisible()
  })
})

test.describe('início e navegação', () => {
  test('início com dados reais da API', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    await expect(page.getByRole('region', { name: 'Tarefas Pendentes' })).toBeVisible()
    await expect(page.getByRole('region', { name: 'Atalhos' }).getByRole('link')).toHaveCount(13)
    await axe()
    await capturar('01-fundacao-inicio')
  })

  for (const [perfil, esperado] of Object.entries(MENU) as [Perfil, string[]][]) {
    test(`menu do perfil ${perfil}`, async ({ entrar, abrirMenu }) => {
      await entrar(perfil)
      const menu = await abrirMenu()
      await expect(menu.getByRole('link')).toHaveText(['Início', ...esperado])
    })
  }

  test('início de um membro mostra somente o permitido', async ({ entrar, capturar, axe }) => {
    await entrar('Membro')
    await axe()
    await capturar('01-fundacao-inicio-membro')
  })

  test('troca de página move o foco, atualiza o título e marca o item atual', async ({
    page,
    entrar,
    abrirMenu,
    axe,
    capturar,
  }) => {
    await entrar()
    const menu = await abrirMenu()
    await menu.getByRole('link', { name: 'Financeiro' }).click()
    await expect(page.getByRole('heading', { level: 1, name: 'Financeiro' })).toBeFocused()
    await expect(page).toHaveTitle('Financeiro · Genova Church')
    await axe()
    await capturar('01-fundacao-navegacao')
    // No celular o módulo fica somente na gaveta.
    const atual = await abrirMenu()
    await expect(atual.getByRole('link', { name: 'Financeiro', exact: true })).toHaveAttribute('aria-current', 'page')
  })

  test('rota proibida mostra acesso negado', async ({ page, entrar, axe, capturar }) => {
    await entrar('Membro')
    await page.goto('/financeiro')
    await expect(page.getByRole('heading', { level: 1, name: 'Acesso restrito' })).toBeVisible()
    await expect(page).toHaveURL(/\/acesso-negado$/)
    await axe()
    await capturar('01-fundacao-acesso-negado')
  })

  test('endereço desconhecido', async ({ page, entrar, axe }) => {
    await entrar()
    await page.goto('/nao-existe')
    await expect(page.getByRole('heading', { level: 1, name: 'Página não encontrada' })).toBeVisible()
    await axe()
  })

  test('gaveta do celular prende o foco e devolve ao acionador', async ({ page, entrar, isMobile, axe, capturar }) => {
    test.skip(!isMobile, 'gaveta existe somente no celular')
    await entrar()
    const acionador = page.getByRole('button', { name: 'Mais opções do menu' })
    await acionador.click()
    const gaveta = page.getByRole('dialog', { name: 'Menu' })
    await expect(gaveta.getByRole('button', { name: 'Fechar' })).toBeFocused()
    await page.keyboard.press('Shift+Tab')
    await expect(gaveta.getByRole('button', { name: 'Sair' })).toBeFocused()
    await page.keyboard.press('Tab')
    await expect(gaveta.getByRole('button', { name: 'Fechar' })).toBeFocused()
    await axe()
    await capturar('01-fundacao-menu')
    await page.keyboard.press('Escape')
    await expect(gaveta).toBeHidden()
    await expect(acionador).toBeFocused()
  })

  test('alto contraste persiste depois de recarregar', async ({ page, entrar, axe, capturar }) => {
    await entrar()
    const botao = page.getByRole('button', { name: 'Alto contraste' })
    await botao.click()
    await expect(botao).toHaveAttribute('aria-pressed', 'true')
    await page.reload()
    await expect(page.locator('html')).toHaveClass(/hc/)
    await expect(page.getByRole('region', { name: 'Tarefas Pendentes' })).toBeVisible()
    await axe()
    await capturar('01-fundacao-alto-contraste')
  })

  test('alvos de toque têm ao menos 44 px', async ({ page, entrar }) => {
    await entrar()
    await expect(page.getByRole('region', { name: 'Tarefas Pendentes' })).toBeVisible()
    const pequenos = await page.locator('a:visible, button:visible').evaluateAll((elementos) =>
      elementos
        .map((e) => ({ texto: e.textContent?.trim(), ...e.getBoundingClientRect().toJSON() }))
        .filter((r) => r.width > 1 && (r.width < 44 || r.height < 44)),
    )
    expect(pequenos).toEqual([])
  })
})

test.describe('offline', () => {
  test('F5 offline bloqueia os dados e a reconexão libera', async ({ page, context, entrar, axe, capturar }) => {
    await entrar()
    await page.evaluate(async () => {
      await navigator.serviceWorker.ready
      if (!navigator.serviceWorker.controller) {
        await new Promise((resolve) => navigator.serviceWorker.addEventListener('controllerchange', resolve))
      }
    })

    await context.setOffline(true)
    await page.reload()
    await expect(page.getByRole('heading', { level: 1, name: 'Dados locais bloqueados' })).toBeVisible()
    await expect(page.getByText('Você está sem conexão')).toBeVisible()
    await axe()
    await capturar('01-fundacao-offline-bloqueado')

    await context.setOffline(false)
    await expect(page.getByRole('heading', { level: 1, name: 'Olá, Exemplo 1!' })).toBeVisible()
  })

  test('o cache do Service Worker não guarda a API', async ({ page, entrar }) => {
    await entrar()
    const urls = await page.evaluate(async () => {
      await navigator.serviceWorker.ready
      const nomes = await caches.keys()
      const chaves = await Promise.all(nomes.map(async (n) => (await caches.open(n)).keys()))
      return chaves.flat().map((r) => new URL(r.url).pathname)
    })
    expect(urls).toContain('/')
    expect(urls.filter((u) => u.startsWith('/api/'))).toEqual([])
  })
})

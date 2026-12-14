import { describe, expect, it } from 'vitest'
import { ApiError } from '@/shared/http/apiError'
import type { AppModule } from '@/shared/types/module'
import { destinoSeguro, focarPrimeiroInvalido, focaveis } from './dom'
import { errosDeCampo, mensagemDeErro } from './errors'
import { formatarCentavos, formatarData, formatarDataHora, formatarDiaData, iniciais } from './format'
import { filtrarMenu, itensDaBarraInferior, montarRegistry } from './registry'
import { useAcao } from './useAcao'
import { uuidv7 } from './uuid'

describe('format', () => {
  it('formata dinheiro, datas e instantes', () => {
    expect(formatarCentavos(123456).replace(/\s/g, ' ')).toBe('R$ 1.234,56')
    expect(formatarData('2026-12-14')).toBe('14/12/2026')
    expect(formatarData('')).toBe('')
    expect(formatarDataHora('2026-12-14T12:00:00Z')).toContain('09:00')
    expect(formatarDataHora('x')).toBe('')
    expect(formatarDiaData('2026-12-20')).toBe('domingo, 20/12')
    expect(formatarDiaData('')).toBe('')
  })

  it('gera até duas iniciais', () => {
    expect(iniciais('  Pessoa  de Exemplo ')).toBe('PE')
    expect(iniciais('pessoa')).toBe('P')
    expect(iniciais('')).toBe('')
  })
})

describe('errors', () => {
  const existe = (key: string) => !key.endsWith('NOVO')

  it('traduz código conhecido e usa o genérico nos demais', () => {
    expect(mensagemDeErro(new ApiError('ERR_X', 422, { a: 1 }), existe)).toEqual({
      key: 'errors.ERR_X',
      params: { a: 1 },
    })
    expect(mensagemDeErro(new ApiError('ERR_NOVO', 500, {}, [], 't-1'), existe).params).toEqual({ trace: 't-1' })
    expect(mensagemDeErro(new ApiError('ERR_NOVO', 500), existe).params).toEqual({ trace: '-' })
    expect(mensagemDeErro(new Error('x'), existe)).toEqual({ key: 'errors.generico', params: { trace: '-' } })
  })

  it('liga os erros 422 aos campos', () => {
    const erro = new ApiError('ERR_VALIDACAO', 422, {}, [
      { field: 'cpf', code: 'ERR_CPF_INVALIDO' },
      { field: 'nome', code: 'ERR_NOVO' },
    ])
    expect(errosDeCampo(erro, existe)).toEqual({ cpf: 'errors.ERR_CPF_INVALIDO', nome: 'errors.campo' })
    expect(errosDeCampo(new Error('x'), existe)).toEqual({})
  })
})

describe('dom', () => {
  it('foca o primeiro campo inválido', () => {
    document.body.innerHTML =
      '<form><input id="a" /><input id="b" aria-invalid="true" /><button disabled>x</button></form>'
    expect(focaveis(document.body).map((e) => e.id)).toEqual(['a', 'b'])
    expect(focarPrimeiroInvalido(document.body)).toBe(true)
    expect(document.activeElement?.id).toBe('b')
    document.body.innerHTML = ''
    expect(focarPrimeiroInvalido(document.body)).toBe(false)
  })

  it.each([
    ['/membros', '/membros'],
    ['https://exemplo.com', '/'],
    ['//exemplo.com', '/'],
    ['/\\exemplo.com', '/'],
    ['/acesso?x=1', '/'],
    [undefined, '/'],
  ])('destino seguro de %s', (entrada, saida) => {
    expect(destinoSeguro(entrada)).toBe(saida)
  })
})

describe('registry', () => {
  const modulo = (id: string, order: number, acao?: string): { default: AppModule } => ({
    default: {
      id,
      routes: [{ path: `/${id}`, component: {} }],
      menu: [{ to: `/${id}`, labelKey: `${id}.menu`, icon: 'home', order, acao }],
    },
  })

  it('junta rotas, menu ordenado e mensagens por id', () => {
    const registry = montarRegistry(
      { a: modulo('b', 30, 'Y'), b: modulo('a', 20), c: { default: { id: 'c', routes: [] } } },
      { '../modules/a/i18n/pt-BR.json': { default: { menu: 'A' } } },
    )
    expect(registry.routes).toHaveLength(2)
    expect(registry.menu.map((m) => m.to)).toEqual(['/a', '/b'])
    expect(registry.messages).toEqual({ a: { menu: 'A' } })
    expect(filtrarMenu(registry.menu, (acao) => !acao)).toHaveLength(1)
    expect(itensDaBarraInferior(registry.menu, 1)).toHaveLength(1)
    const restrito = [{ to: '/m', labelKey: 'm', icon: 'home', order: 1, acao: 'Y', ocultaNoEscopo: 'Proprio' } as const]
    expect(filtrarMenu(restrito, () => true, () => 'Proprio')).toHaveLength(0)
    expect(filtrarMenu(restrito, () => true, () => 'Global')).toHaveLength(1)
    expect(filtrarMenu(restrito, () => true)).toHaveLength(1)
    expect(itensDaBarraInferior(registry.menu)).toHaveLength(2)
  })
})

describe('uuidv7', () => {
  it('tem versão 7, variante e ordena por tempo', () => {
    expect(uuidv7()).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/)
    expect(uuidv7(1000) < uuidv7(2000)).toBe(true)
    expect(uuidv7(1, new Uint8Array(16))).toBe('00000000-0001-7000-8000-000000000000')
  })
})

describe('useAcao', () => {
  const tr = { t: (key: string) => key, te: () => true }

  it('executa uma ação por vez', async () => {
    const { executar, ocupado, invalido } = useAcao(tr)
    let liberar = () => {}
    const primeira = executar(() => new Promise<void>((ok) => (liberar = ok)))
    expect(ocupado.value).toBe(true)
    expect(await executar(async () => undefined)).toBe(false)
    liberar()
    expect(await primeira).toBe(true)
    expect(invalido({})).toBe(false)
    expect(invalido({ nome: 'errors.campo' })).toBe(true)
  })
})

import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { createSession } from '@/shared/session/session'
import { tr } from '@/testing/fakes'
import {
  type Comunicado,
  type ComunicadosRepository,
  createComunicadosRepository,
} from './repository/comunicados.repository'
import { dadosDe, formularioDe, formularioVazio, MAX_IMAGEM_BYTES, tomDaSituacao, validar } from './use-cases/comunicados'
import { useComunicadoViewModel } from './viewmodels/useComunicado.viewmodel'
import { useComunicadoFormViewModel } from './viewmodels/useComunicadoForm.viewmodel'
import { useComunicadosViewModel } from './viewmodels/useComunicados.viewmodel'

const comunicado: Comunicado = {
  id: 'c1',
  titulo: 'Culto de Natal',
  conteudo: 'Venha celebrar.',
  data_publicacao: '2026-12-10',
  validade: '2026-12-25',
  situacao: 'PUBLICADO',
  novo: true,
  imagem_key: 'comunicados/x/figura.png',
}

function fakeRepo() {
  return {
    listar: vi.fn<ComunicadosRepository['listar']>(async () => ({ items: [comunicado], page: 1, page_size: 20, total: 1 })),
    obter: vi.fn<ComunicadosRepository['obter']>(async () => structuredClone(comunicado)),
    criar: vi.fn<ComunicadosRepository['criar']>(async () => ({ id: 'novo' })),
    atualizar: vi.fn<ComunicadosRepository['atualizar']>(async () => undefined),
    publicar: vi.fn<ComunicadosRepository['publicar']>(async () => undefined),
    retirar: vi.fn<ComunicadosRepository['retirar']>(async () => undefined),
    urlImagem: vi.fn<ComunicadosRepository['urlImagem']>(async () => ({ key: 'k', url: '/u' })),
    enviarImagem: vi.fn<ComunicadosRepository['enviarImagem']>(async () => undefined),
  } satisfies ComunicadosRepository
}

const figura = (tipo = 'image/png', tamanho = 3) => new File([new Uint8Array(tamanho)], 'figura', { type: tipo })

describe('comunicados: contrato e regras', () => {
  it('usa os caminhos do contrato', async () => {
    const chamadas: string[] = []
    const fetchFake = (async (url: string, init: RequestInit) => {
      chamadas.push(`${init.method} ${url}`)
      return new Response('{}', { status: 200 })
    }) as typeof fetch
    const repo = createComunicadosRepository(createApiClient({ devUserId: () => null, fetch: fetchFake }), fetchFake)
    const dados = dadosDe(formularioVazio())
    await repo.listar(2)
    await repo.obter('c 1')
    await repo.criar(dados, true)
    await repo.atualizar('c1', dados)
    await repo.publicar('c1')
    await repo.retirar('c1')
    await repo.urlImagem('image/png', 3)
    await repo.enviarImagem('/u', figura())
    expect(chamadas).toEqual([
      'GET /api/comunicados?page=2',
      'GET /api/comunicados/c%201',
      'POST /api/comunicados',
      'PUT /api/comunicados/c1',
      'POST /api/comunicados/c1/publicacao',
      'POST /api/comunicados/c1/retirada',
      'POST /api/comunicados/imagens/url-upload',
      'PUT /u',
    ])
  })

  it('monta o formulário e recusa dados inválidos', () => {
    const form = formularioDe(comunicado)
    expect(dadosDe(form).imagem_key).toBe(comunicado.imagem_key)
    const semOpcionais = formularioDe({ ...comunicado, data_publicacao: null, validade: null, imagem_key: undefined })
    expect(dadosDe(semOpcionais)).toMatchObject({ data_publicacao: null, validade: null, imagem_key: null })
    expect(validar(form, figura(), '2026-12-14')).toEqual({})
    expect(Object.keys(validar(formularioVazio(), null, '2026-12-14'))).toEqual(['titulo', 'conteudo'])
    const vencida = { ...semOpcionais, validade: '2026-12-13' }
    expect(validar(vencida, null, '2026-12-14')).toEqual({ validade: 'errors.ERR_VALIDADE_INVALIDA' })
    expect(validar({ ...form, validade: '2026-12-09' }, null, '2026-12-01')).toHaveProperty('validade')
    expect(validar(form, figura('image/svg+xml'), '2026-12-14')).toEqual({ imagem: 'errors.ERR_IMAGEM_TIPO' })
    for (const tamanho of [0, MAX_IMAGEM_BYTES + 1]) {
      expect(validar(form, figura('image/png', tamanho), '2026-12-14')).toEqual({ imagem: 'errors.ERR_IMAGEM_TAMANHO' })
    }
    expect(tomDaSituacao('RETIRADO')).toBe('danger')
  })
})

describe('comunicados: viewmodels', () => {
  it('lista com paginação e mostra a falha', async () => {
    const repo = fakeRepo()
    const session = createSession()
    const vm = useComunicadosViewModel({ repo, session, tr })
    expect(vm.gerencia.value).toBe(false)
    await vm.carregar()
    expect(vm.itens.value).toHaveLength(1)
    expect(vm.total.value).toBe(1)
    expect(vm.carregando.value).toBe(false)
    repo.listar.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.carregar(2)
    expect(vm.erro.value?.key).toBe('errors.ERR_OFFLINE')
  })

  it('abre o detalhe, publica e retira', async () => {
    const repo = fakeRepo()
    const session = createSession()
    session.permissoes = [{ acao: 'ComunicadoGerenciar', escopo: 'Global' }]
    const vm = useComunicadoViewModel({ id: 'c1', repo, session, tr })
    await vm.carregar()
    expect(vm.gerencia.value).toBe(true)
    expect(vm.comunicado.value?.titulo).toBe('Culto de Natal')
    await vm.publicar()
    expect(repo.publicar).toHaveBeenCalledWith('c1')
    vm.confirmandoRetirada.value = true
    await vm.retirar()
    expect(repo.retirar).toHaveBeenCalledWith('c1')
    expect(vm.confirmandoRetirada.value).toBe(false)
    expect(repo.obter).toHaveBeenCalledTimes(3)
  })

  it('cria com imagem, enviando o arquivo uma única vez', async () => {
    const repo = fakeRepo()
    const aoSalvar = vi.fn()
    const vm = useComunicadoFormViewModel({ repo, tr, hoje: () => '2026-12-14', aoSalvar })
    expect(vm.pronto.value).toBe(true)
    expect(vm.carregando.value).toBe(false)
    await vm.carregar()
    await vm.salvar(true)
    expect(vm.erros.value).toHaveProperty('titulo')
    expect(repo.criar).not.toHaveBeenCalled()

    Object.assign(vm.form, { titulo: ' Aviso ', conteudo: 'Texto' })
    vm.escolher(figura())
    repo.criar.mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    await vm.salvar(true)
    await vm.salvar(false)
    expect(repo.enviarImagem).toHaveBeenCalledTimes(1)
    expect(repo.criar).toHaveBeenLastCalledWith(expect.objectContaining({ titulo: 'Aviso', imagem_key: 'k' }), false)
    expect(aoSalvar).toHaveBeenCalledWith('novo')

    vm.escolher(figura())
    vm.removerImagem()
    expect(vm.arquivo.value).toBeNull()
    expect(vm.form.imagem_key).toBe('')
  })

  it('edita e, se pedido, publica', async () => {
    const repo = fakeRepo()
    const aoSalvar = vi.fn()
    const vm = useComunicadoFormViewModel({ id: 'c1', repo, tr, hoje: () => '2026-12-14', aoSalvar })
    expect(vm.carregando.value).toBe(true)
    await vm.carregar()
    expect(vm.pronto.value).toBe(true)
    expect(vm.situacao.value).toBe('PUBLICADO')
    await vm.salvar(false)
    expect(repo.publicar).not.toHaveBeenCalled()
    await vm.salvar(true)
    expect(repo.atualizar).toHaveBeenCalledWith('c1', expect.objectContaining({ imagem_key: comunicado.imagem_key }))
    expect(repo.publicar).toHaveBeenCalledWith('c1')
    expect(aoSalvar).toHaveBeenLastCalledWith('c1')

    repo.obter.mockRejectedValueOnce(new ApiError('ERR_NAO_ENCONTRADO', 404))
    const falha = useComunicadoFormViewModel({ id: 'x', repo, tr, hoje: () => '2026-12-14', aoSalvar })
    await falha.carregar()
    expect(falha.pronto.value).toBe(false)
  })
})

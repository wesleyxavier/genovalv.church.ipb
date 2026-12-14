/** Importação: leitura, conferência, lotes, retomada, repositório e ViewModel. */
import { readFileSync } from 'node:fs'
import { describe, expect, it, vi } from 'vitest'
import { createApiClient } from '@/shared/http/apiClient'
import { ApiError } from '@/shared/http/apiError'
import { tr } from '@/testing/fakes'
import { createImportacaoRepository, type ImportacaoRepository } from './repository/importacao.repository'
import { conferir, paraCompetencia, paraCpf, paraData, paraValor } from './use-cases/conferir'
import { criarRetomada, dividir, enviarLotes, type LoteEnviado } from './use-cases/enviar'
import { analisar, ArquivoInvalido, MAX_BYTES, montarTabela } from './use-cases/ler-arquivo'
import type { Analise, Conferencia, Contexto, Registro } from './use-cases/tipos'
import { recusas, useImportacaoViewModel } from './viewmodels/useImportacao.viewmodel'

const contexto: Contexto = { hoje: '2026-12-14', fundos: ['GERAL', 'MISSOES'] }
const semPlanilha = () => Promise.reject(new Error('não usada'))
const arquivo = (nome: string, conteudo: string | Uint8Array<ArrayBuffer>) => {
  const file = new File([conteudo], nome)
  const bytes = typeof conteudo === 'string' ? new TextEncoder().encode(conteudo) : conteudo
  // O `File` do jsdom não implementa `arrayBuffer`.
  Object.defineProperty(file, 'arrayBuffer', { value: async () => new Uint8Array(bytes).buffer })
  return file
}
const analise = (nome: string, conteudo: string | Uint8Array<ArrayBuffer>, tipo: 'MEMBROS' | 'SALDOS' = 'MEMBROS') =>
  analisar({ arquivo: arquivo(nome, conteudo), tipo, contexto }, semPlanilha)

function conferida(resultado: Analise): Conferencia {
  if (!resultado.ok) throw new Error(resultado.codigo)
  return resultado.conferencia
}
const codigo = (resultado: Analise) => (resultado.ok ? 'ok' : resultado.codigo)

describe('conversões', () => {
  it('data, competência, valor e CPF', () => {
    expect(paraData('2024-01-05', contexto.hoje)).toBe('2024-01-05')
    expect(paraData('5/1/2024', contexto.hoje)).toBe('2024-01-05')
    expect(paraData(new Date('2024-01-05T00:00:00Z'), contexto.hoje)).toBe('2024-01-05')
    for (const ruim of ['2030-01-01', '2026-02-30', '2026-13-01', 'ontem', new Date('x'), null]) {
      expect(paraData(ruim, contexto.hoje)).toBeNull()
    }
    expect(paraCompetencia('2026-01')).toBe('2026-01')
    expect(paraCompetencia('1/2026')).toBe('2026-01')
    expect(paraCompetencia(new Date('2026-03-01T00:00:00Z'))).toBe('2026-03')
    expect(paraCompetencia('2026-13')).toBeNull()
    expect(paraValor('1.500,00')).toBe(150000)
    expect(paraValor(320.5)).toBe(32050)
    for (const ruim of [0, -1, 1.005, Number.MAX_SAFE_INTEGER, '', 'abc', undefined]) expect(paraValor(ruim)).toBeNull()
    expect(paraCpf('000.000.501-05')).toBe('00000050105')
    expect(paraCpf(50105)).toBe('00000050105')
    for (const ruim of ['11111111111', '00000050106', '123', 'abc']) expect(paraCpf(ruim)).toBeNull()
  })
})

describe('leitura do arquivo', () => {
  it('CSV com BOM, cabeçalho com acento, linha vazia e coluna de perfil ignorada', async () => {
    const texto =
      '﻿Nome Completo;Perfil;Consentimento_EM;CPF\r\nPessoa  Exemplo;Admin;01/02/2024;000.000.501-05\r\n;;;\r\nPessoa Dois;;2024-02-01;\r\n'
    const c = conferida(await analise('membros.CSV', texto))
    expect(c.hash).toMatch(/^MEMBROS-[0-9a-f]{64}$/)
    expect(c.total).toBe(2)
    expect(c.registros).toEqual([
      { linha: 2, nome_completo: 'Pessoa Exemplo', cpf: '00000050105', consentimento_em: '2024-02-01' },
      { linha: 4, nome_completo: 'Pessoa Dois', consentimento_em: '2024-02-01' },
    ])
  })

  it('CSV em Windows-1252, separado por vírgula', async () => {
    const bytes = Uint8Array.from(
      'nome_completo,consentimento_em\nJoão Exemplo,2024-01-01\n',
      (c) => c.charCodeAt(0),
    )
    expect(conferida(await analise('a.csv', bytes)).registros[0]!.nome_completo).toBe('João Exemplo')
  })

  it('XLSX usa o leitor de planilha com os tipos das células', async () => {
    const lerPlanilha = vi.fn().mockResolvedValue([
      ['fundo', 'competencia', 'valor'],
      ['geral', new Date('2026-01-01T00:00:00Z'), 10.5],
    ])
    const resultado = await analisar(
      { arquivo: arquivo('s.xlsx', 'zip'), tipo: 'SALDOS', contexto },
      lerPlanilha,
    )
    expect(conferida(resultado).registros).toEqual([
      { linha: 2, fundo: 'GERAL', competencia: '2026-01', valor_centavos: 1050 },
    ])
    expect(lerPlanilha).toHaveBeenCalledOnce()
  })

  it('erros de formato, tamanho, cabeçalho, limite e conteúdo', async () => {
    expect(codigo(await analise('a.pdf', 'x'))).toBe('ERR_ARQUIVO_FORMATO')
    expect(codigo(await analise('sem-extensao', 'x'))).toBe('ERR_ARQUIVO_FORMATO')
    expect(codigo(await analise('a.csv', ''))).toBe('ERR_ARQUIVO_VAZIO')
    expect(codigo(await analise('a.csv', '\n\n'))).toBe('ERR_ARQUIVO_VAZIO')
    expect(codigo(await analise('a.csv', 'nome_completo;consentimento_em\n'))).toBe('ERR_ARQUIVO_VAZIO')
    expect(codigo(await analise('a.csv', 'nome_completo;consentimento_em\n"aberta;x\n'))).toBe('ERR_ARQUIVO_ILEGIVEL')
    expect(await analise('a.csv', 'nome;x\n1;2\n')).toEqual({
      ok: false,
      codigo: 'ERR_ARQUIVO_CABECALHO',
      params: { colunas: 'nome_completo, consentimento_em' },
    })
    expect(codigo(await analise('a.xlsx', 'lixo'))).toBe('ERR_ARQUIVO_ILEGIVEL')
    const grande = arquivo('a.csv', 'x')
    Object.defineProperty(grande, 'size', { value: MAX_BYTES + 1 })
    const resultado = await analisar({ arquivo: grande, tipo: 'MEMBROS', contexto }, semPlanilha)
    expect(codigo(resultado)).toBe('ERR_ARQUIVO_TAMANHO')
    const linhas = [['nome_completo', 'consentimento_em'], ...Array.from({ length: 5001 }, () => ['a', 'b'])]
    expect(() => montarTabela(linhas, 'MEMBROS')).toThrow(ArquivoInvalido)
    expect(() => montarTabela([], 'MEMBROS')).toThrow('ERR_ARQUIVO_VAZIO')
    expect(() => montarTabela([[null, undefined]], 'MEMBROS')).toThrow('ERR_ARQUIVO_VAZIO')
    expect(() => montarTabela([['fundo', null]], 'SALDOS')).toThrow('ERR_ARQUIVO_CABECALHO')
  })

  it('os modelos para download são válidos', async () => {
    for (const tipo of ['MEMBROS', 'SALDOS'] as const) {
      const bytes = readFileSync(`public/modelos/modelo-${tipo.toLowerCase()}.csv`)
      const c = conferida(await analise('modelo.csv', new Uint8Array(bytes), tipo))
      expect(c.rejeitadas).toEqual([])
      expect(c.registros).toHaveLength(2)
    }
  })
})

describe('conferência', () => {
  const tabela = (linhas: Record<string, unknown>[]) => ({
    linhas: linhas.map((celulas, i) => ({ linha: i + 2, celulas })),
  })
  const motivos = (c: Omit<Conferencia, 'hash'>) => c.rejeitadas.map((r) => r.problemas.map((p) => p.codigo))

  it('membros: motivos por linha, consentimento e CPF repetido', () => {
    const valida = {
      nome_completo: 'Pessoa Exemplo',
      nome_exibicao: 'Exemplo',
      cpf: '00000050105',
      telefone: '(00) 00000-0000',
      email: 'a@example.com',
      data_batismo: '2020-01-01',
      vinculo: 'visitante',
      consentimento_em: '2024-01-01',
    }
    const c = conferir(
      'MEMBROS',
      tabela([
        valida,
        valida,
        { nome_completo: 'Pessoa Sem Termo' },
        {
          nome_completo: 'X',
          nome_exibicao: 'Y',
          cpf: '1',
          telefone: 'abc',
          email: 'a@b',
          data_batismo: '2030-01-01',
          vinculo: 'outro',
          consentimento_em: 'ontem',
        },
        { nome_completo: 'Telefone Curto', telefone: '123', email: `${'a'.repeat(120)}@x.com`, consentimento_em: '2024-01-01' },
      ]),
      contexto,
    )
    expect(c.registros).toHaveLength(1)
    expect(c.registros[0]).toMatchObject({ vinculo: 'VISITANTE', telefone: '(00) 00000-0000' })
    expect(motivos(c)).toEqual([
      ['ERR_CPF_REPETIDO_ARQUIVO'],
      ['ERR_CONSENTIMENTO_OBRIGATORIO'],
      [
        'ERR_NOME_INVALIDO',
        'ERR_NOME_EXIBICAO_INVALIDO',
        'ERR_CPF_INVALIDO',
        'ERR_TELEFONE_INVALIDO',
        'ERR_EMAIL_INVALIDO',
        'ERR_DATA_BATISMO_INVALIDA',
        'ERR_VINCULO_INVALIDO',
        'ERR_CONSENTIMENTO_INVALIDO',
      ],
      ['ERR_TELEFONE_INVALIDO', 'ERR_EMAIL_INVALIDO'],
    ])
  })

  it('saldos: fundo, competência, valor, descrição e repetição', () => {
    const valida = { fundo: 'GERAL', competencia: '2026-01', valor: '10', descricao: 'Saldo fictício' }
    const c = conferir(
      'SALDOS',
      tabela([valida, valida, { fundo: 'X', competencia: '2027-01', valor: '0', descricao: 'ab' }, {}]),
      contexto,
    )
    expect(c.registros).toEqual([
      { linha: 2, fundo: 'GERAL', competencia: '2026-01', valor_centavos: 1000, descricao: 'Saldo fictício' },
    ])
    expect(motivos(c)).toEqual([
      ['ERR_SALDO_REPETIDO_ARQUIVO'],
      ['ERR_FUNDO_INVALIDO', 'ERR_COMPETENCIA_FUTURA', 'ERR_VALOR_INVALIDO', 'ERR_DESCRICAO_INVALIDA'],
      ['ERR_FUNDO_INVALIDO', 'ERR_COMPETENCIA_INVALIDA', 'ERR_VALOR_INVALIDO'],
    ])
  })
})

function memoria() {
  const dados = new Map<string, string>()
  return {
    dados,
    retomada: criarRetomada({
      getItem: (k) => dados.get(k) ?? null,
      setItem: (k, v) => void dados.set(k, v),
      removeItem: (k) => void dados.delete(k),
    }),
  }
}
const registros = (n: number): Registro[] => Array.from({ length: n }, (_, i) => ({ linha: i + 2 }))
const conferencia = (n: number): Conferencia => ({
  tipo: 'MEMBROS',
  hash: 'h',
  total: n,
  registros: registros(n),
  rejeitadas: [],
})

describe('envio em lotes', () => {
  it('divide em lotes de até 50', () => {
    expect(dividir(registros(101)).map((l) => l.length)).toEqual([50, 50, 1])
    expect(dividir([])).toEqual([])
  })

  it('retoma depois da falha com o mesmo import_id e sem repetir lotes', async () => {
    const { retomada, dados } = memoria()
    const enviados: LoteEnviado[] = []
    const enviarLote = vi
      .fn()
      .mockResolvedValueOnce({ lote_seq: 1, inseridos: 50, ignorados: 0 })
      .mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
      .mockResolvedValueOnce({ lote_seq: 2, inseridos: 9, ignorados: 1 })
    const gerarId = vi.fn().mockReturnValue('id-1')
    const envio = { repo: { enviarLote }, retomada, gerarId, enviados, aoEnviar: (l: LoteEnviado) => enviados.push(l) }

    await expect(enviarLotes(conferencia(60), envio)).rejects.toThrow('ERR_OFFLINE')
    expect(dados.get('genova.importacao.h')).toBe('id-1')
    await enviarLotes(conferencia(60), envio)
    expect(enviarLote.mock.calls.map(([l]) => [l.import_id, l.lote_seq])).toEqual([
      ['id-1', 1],
      ['id-1', 2],
      ['id-1', 2],
    ])
    expect(enviados[1]).toMatchObject({ primeiraLinha: 52, ultimaLinha: 61 })
    expect(gerarId).toHaveBeenCalledOnce()
    expect(dados.size).toBe(0)
  })
})

describe('repositório', () => {
  it('envia o lote com chave de idempotência e lê os códigos dos fundos', async () => {
    const fetch = vi.fn().mockImplementation(async (url: string) =>
      new Response(JSON.stringify(url.endsWith('fundos') ? { items: [{ codigo: 'GERAL' }] } : { lote_seq: 1 })),
    )
    const repo = createImportacaoRepository(createApiClient({ fetch, devUserId: () => null }))
    await repo.enviarLote({ import_id: 'i', lote_seq: 1, tipo: 'MEMBROS', registros: [] })
    expect(await repo.fundos()).toEqual(['GERAL'])
    expect(fetch.mock.calls[0]![0]).toBe('/api/importacao/lote')
    expect(fetch.mock.calls[0]![1].headers['idempotency-key']).toHaveLength(36)
  })
})

describe('viewmodel', () => {
  function montar(opcoes: { acoes?: string[]; analise?: Analise; online?: boolean } = {}) {
    const repo: ImportacaoRepository = {
      enviarLote: vi.fn().mockImplementation(async (l) => ({ lote_seq: l.lote_seq, inseridos: l.registros.length, ignorados: 0 })),
      fundos: vi.fn().mockResolvedValue(['GERAL']),
    }
    const analisarArquivo = vi.fn().mockResolvedValue(opcoes.analise ?? { ok: true, conferencia: conferencia(2) })
    const { retomada } = memoria()
    const vm = useImportacaoViewModel({
      repo,
      tr,
      pode: (a) => (opcoes.acoes ?? ['ImportarMembros', 'ImportarSaldos']).includes(a),
      analisar: analisarArquivo,
      retomada,
      gerarId: () => 'id',
      agora: () => new Date('2026-12-14T12:00:00Z'),
      online: () => opcoes.online ?? true,
    })
    return { vm, repo, analisarArquivo, retomada }
  }

  it('tipos conforme o perfil', () => {
    expect(montar().vm.tipos).toEqual(['MEMBROS', 'SALDOS'])
    expect(montar({ acoes: ['ImportarSaldos'] }).vm.tipo.value).toBe('SALDOS')
    expect(montar({ acoes: [] }).vm.tipo.value).toBe('MEMBROS')
  })

  it('confere sem enviar, importa e reinicia', async () => {
    const { vm, repo, analisarArquivo, retomada } = montar()
    await vm.conferir()
    expect(vm.erroArquivo.value?.key).toBe('errors.ERR_ARQUIVO_AUSENTE')
    vm.escolherArquivo(arquivo('a.csv', 'x'))
    vm.escolherTipo('SALDOS')
    retomada.gravar('h', 'antigo')
    const primeira = vm.conferir()
    const segunda = vm.conferir()
    await Promise.all([primeira, segunda])
    expect(analisarArquivo).toHaveBeenCalledOnce()
    expect(analisarArquivo.mock.calls[0]![0].contexto).toEqual({ hoje: '2026-12-14', fundos: ['GERAL'] })
    expect(vm.passo.value).toBe(2)
    expect(vm.retomando.value).toBe(true)
    expect(vm.totalDeLotes.value).toBe(1)
    expect(repo.enviarLote).not.toHaveBeenCalled()

    await vm.importar()
    expect(vm.passo.value).toBe(3)
    expect(vm.concluido.value).toBe(true)
    expect(vm.totais.value).toEqual({ inseridos: 2, ignorados: 0 })
    await vm.importar()
    expect(repo.enviarLote).toHaveBeenCalledOnce()

    vm.reiniciar()
    expect(vm.passo.value).toBe(1)
    expect(vm.arquivo.value).toBeNull()
    expect(vm.totalDeLotes.value).toBe(0)
    vm.escolherArquivo(null)
    await vm.importar()
    expect(vm.passo.value).toBe(1)
  })

  it('lote recusado mostra as linhas e permite retomar', async () => {
    const { vm, repo } = montar()
    vm.escolherArquivo(arquivo('a.csv', 'x'))
    await vm.conferir()
    vi.mocked(repo.enviarLote).mockRejectedValueOnce(
      new ApiError('ERR_LOTE_INVALIDO', 422, { linha: 2 }, [{ field: 'cpf', code: 'ERR_CPF_INVALIDO', params: { linha: 2 } }]),
    )
    await vm.importar()
    expect(vm.erro.value?.key).toBe('errors.ERR_LOTE_INVALIDO')
    expect(vm.recusadas.value).toEqual([{ linha: 2, codigo: 'ERR_CPF_INVALIDO' }])
    await vm.importar()
    expect(vm.concluido.value).toBe(true)
    expect(vm.recusadas.value).toEqual([])
  })

  it('recusas sem campos usam a linha do erro', () => {
    expect(recusas(new ApiError('ERR_SALDO_JA_INFORMADO', 409, { linha: 3 }))).toEqual([
      { linha: 3, codigo: 'ERR_SALDO_JA_INFORMADO' },
    ])
    expect(recusas(new ApiError('ERR_OFFLINE', 0))).toEqual([])
    expect(recusas(new Error('x'))).toEqual([])
  })

  it('erros de análise e sem rede', async () => {
    const invalido = montar({ analise: { ok: false, codigo: 'ERR_ARQUIVO_LINHAS', params: { maximo: 5000 } } })
    invalido.vm.escolherArquivo(arquivo('a.csv', 'x'))
    await invalido.vm.conferir()
    expect(invalido.vm.erroArquivo.value).toEqual({ key: 'errors.ERR_ARQUIVO_LINHAS', params: { maximo: 5000 } })
    expect(invalido.vm.passo.value).toBe(1)

    const falho = montar({ online: false })
    falho.vm.escolherArquivo(arquivo('a.csv', 'x'))
    falho.analisarArquivo.mockRejectedValueOnce(new Error('worker'))
    await falho.vm.conferir()
    expect(falho.vm.erroArquivo.value?.key).toBe('errors.ERR_ARQUIVO_ILEGIVEL')
    vi.mocked(falho.repo.fundos).mockRejectedValueOnce(new ApiError('ERR_OFFLINE', 0))
    falho.vm.escolherTipo('SALDOS')
    await falho.vm.conferir()
    expect(falho.vm.erroArquivo.value?.key).toBe('errors.ERR_OFFLINE')

    await falho.vm.conferir()
    await falho.vm.importar()
    expect(falho.repo.enviarLote).not.toHaveBeenCalled()
  })
})

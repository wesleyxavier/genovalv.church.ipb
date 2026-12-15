/** Arquivos CSV e XLSX fictícios montados na hora, para cada execução ter dados inéditos. */
import { crc32 } from 'node:zlib'

export type Celula = string | number

export const csv = (linhas: Celula[][]) =>
  Buffer.from(`﻿${linhas.map((l) => l.join(';')).join('\r\n')}\r\n`, 'utf8')

const escapar = (texto: string) => texto.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

function folha(linhas: Celula[][]): string {
  const xml = linhas.map((linha, i) => {
    const celulas = linha.map((valor, j) => {
      const ref = `${String.fromCharCode(65 + j)}${i + 1}`
      return typeof valor === 'number'
        ? `<c r="${ref}"><v>${valor}</v></c>`
        : `<c r="${ref}" t="inlineStr"><is><t>${escapar(valor)}</t></is></c>`
    })
    return `<row r="${i + 1}">${celulas.join('')}</row>`
  })
  return `<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>${xml.join('')}</sheetData></worksheet>`
}

/** ZIP sem compressão, suficiente para um `.xlsx`. */
function zip(arquivos: [string, string][]): Buffer {
  const locais: Buffer[] = []
  const indice: Buffer[] = []
  let posicao = 0
  for (const [nome, conteudo] of arquivos) {
    const dados = Buffer.from(conteudo, 'utf8')
    const caminho = Buffer.from(nome, 'utf8')
    const crc = crc32(dados)
    const local = Buffer.alloc(30)
    local.writeUInt32LE(0x04034b50, 0)
    local.writeUInt16LE(20, 4)
    local.writeUInt32LE(crc, 14)
    local.writeUInt32LE(dados.length, 18)
    local.writeUInt32LE(dados.length, 22)
    local.writeUInt16LE(caminho.length, 26)
    const central = Buffer.alloc(46)
    central.writeUInt32LE(0x02014b50, 0)
    central.writeUInt16LE(20, 4)
    central.writeUInt16LE(20, 6)
    central.writeUInt32LE(crc, 16)
    central.writeUInt32LE(dados.length, 20)
    central.writeUInt32LE(dados.length, 24)
    central.writeUInt16LE(caminho.length, 28)
    central.writeUInt32LE(posicao, 42)
    locais.push(local, caminho, dados)
    indice.push(central, caminho)
    posicao += local.length + caminho.length + dados.length
  }
  const diretorio = Buffer.concat(indice)
  const fim = Buffer.alloc(22)
  fim.writeUInt32LE(0x06054b50, 0)
  fim.writeUInt16LE(arquivos.length, 8)
  fim.writeUInt16LE(arquivos.length, 10)
  fim.writeUInt32LE(diretorio.length, 12)
  fim.writeUInt32LE(posicao, 16)
  return Buffer.concat([...locais, diretorio, fim])
}

export function xlsx(linhas: Celula[][]): Buffer {
  const pacote = 'http://schemas.openxmlformats.org/package/2006'
  const documento = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
  return zip([
    [
      '[Content_Types].xml',
      `<Types xmlns="${pacote}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>`,
    ],
    [
      '_rels/.rels',
      `<Relationships xmlns="${pacote}/relationships"><Relationship Id="rId1" Type="${documento}/officeDocument" Target="xl/workbook.xml"/></Relationships>`,
    ],
    [
      'xl/workbook.xml',
      `<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="${documento}"><sheets><sheet name="Dados" sheetId="1" r:id="rId1"/></sheets></workbook>`,
    ],
    [
      'xl/_rels/workbook.xml.rels',
      `<Relationships xmlns="${pacote}/relationships"><Relationship Id="rId1" Type="${documento}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>`,
    ],
    ['xl/worksheets/sheet1.xml', folha(linhas)],
  ])
}

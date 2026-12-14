/** Web Worker da importação: lê e confere o arquivo sem travar a tela (PRD §6.3). */
// Versão sem sub-workers: a CSP só permite `worker-src 'self'`.
import { readSheet } from 'read-excel-file/universal-single-thread'
import { analisar } from '@/modules/importacao/use-cases/ler-arquivo'
import type { Pedido } from '@/modules/importacao/use-cases/tipos'

const escopo = self as unknown as Worker

escopo.addEventListener('message', async (evento: MessageEvent<Pedido>) => {
  escopo.postMessage(await analisar(evento.data, async (dados) => await readSheet(dados)))
})

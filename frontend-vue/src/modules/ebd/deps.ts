/** Composition root da EBD: liga os use cases às implementações do navegador. */
import { i18n } from '@/app/i18n'
import { encryptedCache, outbox } from '@/infrastructure/offline'
import { announce } from '@/shared/composables/useAnnouncer'
import { api } from '@/shared/http/apiClient'
import { enviarMutacao } from '@/shared/http/enviarMutacao'
import { session } from '@/shared/session/session'
import type { Tradutor } from '@/shared/types/tradutor'
import { createEbdRepository, type ResultadoGravacao } from './repository/ebd.repository'
import { aplicarResposta, type EbdDeps, prepararPacote } from './use-cases/offline'

export const ebdDeps: EbdDeps = {
  repo: createEbdRepository(api),
  cache: encryptedCache,
  outbox,
  sender: enviarMutacao,
  userId: () => session.usuario?.id ?? null,
  online: () => navigator.onLine,
  agora: () => new Date(),
}

const traduzir = i18n.global.t as (key: string, params?: Record<string, unknown>) => string
export const tradutor: Tradutor = {
  t: (key, params) => traduzir(key, params ?? {}),
  te: (key) => i18n.global.te(key),
}

// Vale também para o envio em segundo plano, quando nenhuma tela da EBD está aberta.
outbox.onSent(async (item, request, resposta) => {
  await aplicarResposta(ebdDeps, item, request, resposta)
  for (const aviso of (resposta as Partial<ResultadoGravacao> | undefined)?.warnings ?? []) {
    announce(tradutor.t(`ebd.avisos.${aviso}`), 'assertive')
  }
})

/** Envia o que ficou pendente e guarda as turmas para o uso sem rede. */
export async function sincronizarEbd(): Promise<void> {
  await outbox.flush(enviarMutacao)
  await prepararPacote(ebdDeps)
}

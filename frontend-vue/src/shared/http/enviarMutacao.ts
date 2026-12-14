import type { Sender } from '@/infrastructure/offline/outbox_queue'
import { api } from './apiClient'

/** Envia um item da Outbox reutilizando a `Idempotency-Key` gerada no enfileiramento. */
export const enviarMutacao: Sender = (request, idempotencyKey) =>
  api.request(request.method, request.path, { body: request.body, idempotencyKey })

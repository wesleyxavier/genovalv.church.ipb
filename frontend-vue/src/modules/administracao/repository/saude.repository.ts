import { type ApiClient, api } from '@/shared/http/apiClient'

export interface SaudeRepository {
  health(): Promise<{ status: string }>
}

export function createSaudeRepository(client: ApiClient = api): SaudeRepository {
  return { health: () => client.get<{ status: string }>('/health') }
}

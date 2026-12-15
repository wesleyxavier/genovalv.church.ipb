/** Usuário fictício escolhido na tela de acesso de desenvolvimento (design D7). */
const CHAVE = 'genova.devUserId'

export const devUser = {
  get: (): string | null => localStorage.getItem(CHAVE),
  set: (id: string): void => localStorage.setItem(CHAVE, id),
  clear: (): void => localStorage.removeItem(CHAVE),
}

export type DevUserStore = typeof devUser

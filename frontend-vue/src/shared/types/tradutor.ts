/** Parte do `vue-i18n` que os ViewModels usam. */
export interface Tradutor {
  t: (key: string, params?: Record<string, unknown>) => string
  te: (key: string) => boolean
}

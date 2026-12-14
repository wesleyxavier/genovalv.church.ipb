import { createI18n, type LocaleMessageValue } from 'vue-i18n'
import shared from '@/shared/i18n/pt-BR.json'
import { registry } from './module-registry'

const messages = { ...shared, ...registry.messages } as unknown as Record<string, LocaleMessageValue>

export const i18n = createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': messages } })

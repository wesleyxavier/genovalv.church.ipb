/** Descobre os módulos em build time: um módulo novo não edita arquivo central. */
import { montarRegistry } from '@/shared/helpers/registry'
import type { AppModule } from '@/shared/types/module'

export const registry = montarRegistry(
  import.meta.glob<{ default: AppModule }>('../modules/*/index.ts', { eager: true }),
  import.meta.glob<{ default: unknown }>('../modules/*/i18n/pt-BR.json', { eager: true }),
)

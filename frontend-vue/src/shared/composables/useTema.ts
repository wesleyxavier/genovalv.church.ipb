import { ref } from 'vue'

export const TEMAS = ['claro', 'escuro', 'automatico'] as const
export type Tema = (typeof TEMAS)[number]

const CHAVE = 'genova.tema'
const ESCURO_DO_APARELHO = '(prefers-color-scheme: dark)'
const tema = ref<Tema>('automatico')
let ouvindo = false

/** Ausente em ambientes sem `matchMedia`: o automático fica no claro. */
const consulta = () => window.matchMedia?.(ESCURO_DO_APARELHO)

function aplicar() {
  const escuro = tema.value === 'escuro' || (tema.value === 'automatico' && Boolean(consulta()?.matches))
  document.documentElement.classList.toggle('escuro', escuro)
}

/** Tema de cada aparelho em `localStorage`; `automatico` acompanha o sistema. */
export function useTema() {
  return {
    tema,
    restaurar() {
      const salvo = localStorage.getItem(CHAVE)
      tema.value = TEMAS.find((t) => t === salvo) ?? 'automatico'
      aplicar()
      if (!ouvindo) {
        consulta()?.addEventListener('change', aplicar)
        ouvindo = true
      }
    },
    escolher(novo: Tema) {
      tema.value = novo
      localStorage.setItem(CHAVE, novo)
      aplicar()
    },
  }
}

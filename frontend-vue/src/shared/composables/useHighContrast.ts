import { ref } from 'vue'

const CHAVE = 'genova.altoContraste'
const ativo = ref(false)

function aplicar(valor: boolean) {
  ativo.value = valor
  document.documentElement.classList.toggle('hc', valor)
}

/** Tema Alto Contraste persistido em `localStorage`. */
export function useHighContrast() {
  return {
    ativo,
    restaurar: () => aplicar(localStorage.getItem(CHAVE) === '1'),
    alternar() {
      aplicar(!ativo.value)
      localStorage.setItem(CHAVE, ativo.value ? '1' : '0')
    },
  }
}

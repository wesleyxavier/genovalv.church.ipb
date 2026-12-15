const FOCAVEIS =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'

export function focaveis(container: ParentNode): HTMLElement[] {
  return Array.from(container.querySelectorAll<HTMLElement>(FOCAVEIS))
}

/** Leva o foco ao primeiro campo com `aria-invalid="true"` (PRD §3). */
export function focarPrimeiroInvalido(container: ParentNode): boolean {
  const campo = container.querySelector<HTMLElement>('[aria-invalid="true"]')
  campo?.focus()
  return Boolean(campo)
}

/** Destino interno seguro após o acesso: nunca uma URL externa. */
export function destinoSeguro(destino: unknown): string {
  if (typeof destino !== 'string' || !destino.startsWith('/') || /^\/[/\\]/.test(destino)) return '/'
  return destino.startsWith('/acesso') ? '/' : destino
}

/** Item de menu atual, incluindo as subpáginas do módulo. */
export function ativo(caminho: string, destino: string): boolean {
  return caminho === destino || (destino !== '/' && caminho.startsWith(`${destino}/`))
}

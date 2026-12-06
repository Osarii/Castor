/** Cede un turno para mostrar progreso y atender Cancelar, sin esperar al dibujo. */
export async function aplicarAcciones<T>(acciones: readonly T[], vigente: () => boolean, aplicar: (a: T, indice: number) => void, progreso: (a: T, indice: number) => void) {
  for (const [i, a] of acciones.entries()) {
    if (!vigente()) return false;
    progreso(a, i);
    await new Promise<void>(resolver => setTimeout(resolver, 0));
    if (!vigente()) return false;
    aplicar(a, i);
  }
  return true;
}

export function contarAvisosResueltos(avisos: readonly { resuelto: boolean }[]): number {
  return avisos.filter(aviso => aviso.resuelto).length;
}

export function contarEquiposEnLinea(equipos: readonly { enLinea: boolean }[]): number {
  return equipos.filter(equipo => equipo.enLinea).length;
}

export const CLAVE_BARRA = 'quimera-barra-inferior-v1';
export const CLAVE_ATENCION = 'quimera-barra-atencion-v1';

export function leerBarraAbierta(valor: string | null): boolean {
  return valor === 'abierta';
}

export function alternarBarra(abierta: boolean): boolean {
  return !abierta;
}

export function textoVentanas(cantidad: number): string {
  return `${cantidad} ${cantidad === 1 ? 'ventana' : 'ventanas'}`;
}

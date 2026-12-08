import { leerColeccion, type Nota } from './coleccionNotasModelo';

const CLAVE = 'quimera:notas-rapidas:v1';
const COLECCION = 'quimera:notas-rapidas:v2';

export function cargarColeccion(): Nota[] {
  const guardado = localStorage.getItem(COLECCION);
  return leerColeccion(guardado, guardado === null ? localStorage.getItem(CLAVE) : null);
}

export function guardarColeccion(notas: readonly Nota[]): void {
  localStorage.setItem(COLECCION, JSON.stringify(notas));
}

export function leerNotas(): string {
  try { return localStorage.getItem(CLAVE) ?? ''; } catch { return ''; }
}
export function guardarNotas(texto: string): boolean {
  try { localStorage.setItem(CLAVE, texto); return true; } catch { return false; }
}

export async function copiarNotas(texto: string): Promise<void> {
  await navigator.clipboard.writeText(texto);
}

export function exportarNotas(texto: string, nombre = 'quimera-notas.md'): void {
  const blob = new Blob([texto], { type: 'text/markdown;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  let enlace: HTMLAnchorElement | undefined;
  try {
    enlace = document.createElement('a');
    enlace.href = url;
    enlace.download = nombre;
    document.body.appendChild(enlace);
    enlace.click();
  } finally {
    try { enlace?.remove(); }
    finally { URL.revokeObjectURL(url); }
  }
}

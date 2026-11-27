const CLAVE = 'quimera:notas-rapidas:v1';
export function leerNotas(): string {
  try { return localStorage.getItem(CLAVE) ?? ''; } catch { return ''; }
}
export function guardarNotas(texto: string): boolean {
  try { localStorage.setItem(CLAVE, texto); return true; } catch { return false; }
}

const CLAVE = 'quimera:notas-rapidas:v1';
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

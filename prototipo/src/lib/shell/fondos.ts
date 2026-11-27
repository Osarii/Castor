export const CLAVE_FONDO = 'quimera-fondo-v1';
export const MAX_IMAGEN = 150 * 1024 * 1024;
export const MAX_ASCII = 20_000;
export const PARES = [
  { id: 'cielo', nombre: 'Cielo', anterior: '#A9D8E8' },
  { id: 'bruma', nombre: 'Bruma', anterior: '#D8EFF5' },
  { id: 'nieve', nombre: 'Nieve', anterior: '#F6FAF9' },
  { id: 'noche', nombre: 'Noche', anterior: '#211B1B' },
  { id: 'granate', nombre: 'Granate', anterior: '#8C0E03' },
] as const;
export type ParFondo = (typeof PARES)[number]['id'];
export function parFondo(valor: unknown): ParFondo {
  return PARES.find(p => p.id === valor || p.anterior === valor)?.id ?? 'cielo';
}
export type Fondo = { tipo: 'predeterminado' | 'color' | 'imagen' | 'ascii'; color: string; ajuste: 'cubrir' | 'contener' | 'centrar'; atenuacion: number; ascii: string };
export const FONDO_INICIAL: Fondo = { tipo: 'predeterminado', color: 'cielo', ajuste: 'cubrir', atenuacion: 20, ascii: '' };

export function normalizarFondo(valor: unknown): Fondo {
  if (!valor || typeof valor !== 'object') return { ...FONDO_INICIAL };
  const v = valor as Record<string, unknown>;
  return {
    tipo: v.tipo === 'color' || v.tipo === 'imagen' || v.tipo === 'ascii' ? v.tipo : 'predeterminado',
    color: parFondo(v.color),
    ajuste: v.ajuste === 'contener' || v.ajuste === 'centrar' ? v.ajuste : 'cubrir',
    atenuacion: typeof v.atenuacion === 'number' && Number.isFinite(v.atenuacion) ? Math.max(0, Math.min(80, Math.round(v.atenuacion))) : 20,
    ascii: typeof v.ascii === 'string' ? v.ascii.slice(0, MAX_ASCII) : '',
  };
}

export function leerFondo(texto: string | null): Fondo {
  try { return normalizarFondo(texto ? JSON.parse(texto) : null); }
  catch { return { ...FONDO_INICIAL }; }
}

export function tipoImagen(bytes: Uint8Array): string | null {
  if (bytes.length >= 8 && [137,80,78,71,13,10,26,10].every((b,i) => bytes[i] === b)) return 'image/png';
  if (bytes.length >= 3 && bytes[0] === 255 && bytes[1] === 216 && bytes[2] === 255) return 'image/jpeg';
  if (bytes.length >= 6 && ['GIF89a', 'GIF87a'].includes(String.fromCharCode(...bytes.slice(0,6)))) return 'image/gif';
  if (bytes.length >= 12 && String.fromCharCode(...bytes.slice(0,4)) === 'RIFF' && String.fromCharCode(...bytes.slice(8,12)) === 'WEBP') return 'image/webp';
  return null;
}

export async function validarImagen(archivo: File): Promise<Blob> {
  if (!archivo.size || archivo.size > MAX_IMAGEN) throw new Error('La imagen debe ocupar entre 1 byte y 150 MiB.');
  const tipo = tipoImagen(new Uint8Array(await archivo.slice(0, 12).arrayBuffer()));
  if (!tipo || archivo.type !== tipo) throw new Error('Solo se aceptan archivos PNG, JPG, WebP o GIF auténticos.');
  return new Blob([archivo], { type: tipo });
}

export const ASCII_INCORPORADOS = [
  { nombre: 'Constelación', cuadros: ['       .       +\n   *       .\n       +       *', '   .       *\n       +       .\n   *       +'] },
  { nombre: 'Horizonte', cuadros: ['       .  *  .\n  /\\     /\\\n /  \\___/  \\\n/           \\'] },
];

export function cuadrosAscii(texto: string): string[] {
  return texto.slice(0, MAX_ASCII).split(/\n\s*---\s*\n/).slice(0, 12).map(c => c.trim()).filter(Boolean);
}

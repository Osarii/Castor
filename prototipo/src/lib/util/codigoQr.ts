// Utilidad compartida para códigos criptográficos de vinculación QR (8 caracteres sin ambiguos).

export const ALFABETO_QR = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
export const LONGITUD_CODIGO_QR = 8;
/** Capacidad del generador local (versión 3, corrección L). */
export const CAPACIDAD_QR_BYTES = 53;
export const VIGENCIA_QR_MS = 2 * 60 * 1000;

/** Genera un código aleatorio criptográfico de 8 caracteres sin caracteres ambiguos (O/0/I/1). */
export function generarCodigoSeguro(): string {
  const bytes = new Uint8Array(LONGITUD_CODIGO_QR);
  crypto.getRandomValues(bytes);
  let out = '';
  for (let i = 0; i < LONGITUD_CODIGO_QR; i++) {
    out += ALFABETO_QR[bytes[i] % ALFABETO_QR.length];
  }
  return out;
}

/** Construye el contenido que va dentro del QR: URL completa si existe VITE_URL_MOVIL, si no solo el código. */
export function construirCargaQr(codigo: string, urlMovil?: string): string {
  const base = (urlMovil ?? '').trim();
  if (!base) return codigo;
  let destino: URL;
  try { destino = new URL(base); } catch { return codigo; }
  if (destino.protocol !== 'https:' || destino.username || destino.password) return codigo;
  destino.searchParams.set('c', codigo);
  const url = destino.toString();
  // El generador local solo admite 53 bytes: una URL más larga se cortaba y el QR quedaba roto.
  // En ese caso el QR lleva solo el código, que es lo que lee el escáner de la app móvil.
  return new TextEncoder().encode(url).length <= CAPACIDAD_QR_BYTES ? url : codigo;
}

/** Extrae y normaliza un código de vinculación desde texto directo o desde una URL con ?c=<codigo>. */
export function extraerCodigoQr(entrada: string): string | null {
  const limpio = entrada.trim();
  if (!limpio) return null;

  let candidato = limpio;
  if (limpio.includes('://') || limpio.includes('?c=') || limpio.includes('&c=')) {
    try {
      const u = new URL(limpio.startsWith('http') ? limpio : `https://quimera.local/${limpio.replace(/^\?/, '?')}`);
      const c = u.searchParams.get('c');
      if (c) candidato = c;
    } catch {
      const m = limpio.match(/[?&]c=([A-Za-z0-9-]+)/);
      if (m?.[1]) candidato = m[1];
    }
  }

  const normalizado = candidato.replace(/[^A-Za-z0-9]/g, '').toUpperCase();
  if (normalizado.length < 6 || normalizado.length > 12) return null;
  return normalizado;
}

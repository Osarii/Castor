// Configuración del servicio puente Quimera → Fiber.
// Lee puente/.env (o el archivo indicado) y nunca imprime claves ni tokens.
import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export type ConfigPuente = {
  supabaseUrl: string;
  supabaseServiceRoleKey: string;
  fiberUrl: string;
  fiberDir: string;
  manifestPlantilla: string;
  intervaloMs: number;
};

const HOSTS_LOOPBACK = new Set(['127.0.0.1', 'localhost', '::1', '[::1]']);

/** Verifica que una URL apunte estrictamente a loopback (127.0.0.1, localhost o ::1). */
export function validarUrlLoopback(urlCruda: string): string {
  let parsed: URL;
  try {
    parsed = new URL(urlCruda);
  } catch {
    throw new Error('FIBER_URL no es una URL válida.');
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
    throw new Error('FIBER_URL debe usar protocolo http o https.');
  }
  if (!HOSTS_LOOPBACK.has(parsed.hostname.toLowerCase())) {
    throw new Error('FIBER_URL solo puede apuntar a loopback (127.0.0.1, localhost o ::1).');
  }
  return parsed.origin;
}

/** Parsea líneas KEY=VALUE de un archivo .env sin ejecutar nada. */
export function parsearEnv(contenido: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const lineaCruda of contenido.split(/\r?\n/)) {
    const linea = lineaCruda.trim();
    if (!linea || linea.startsWith('#')) continue;
    const eq = linea.indexOf('=');
    if (eq <= 0) continue;
    const clave = linea.slice(0, eq).trim();
    let valor = linea.slice(eq + 1).trim();
    if (
      (valor.startsWith('"') && valor.endsWith('"')) ||
      (valor.startsWith("'") && valor.endsWith("'"))
    ) {
      valor = valor.slice(1, -1);
    }
    out[clave] = valor;
  }
  return out;
}

/** Carga y valida la configuración del puente desde un mapa de variables o puente/.env. */
export function cargarConfigPuente(
  envExterno?: Record<string, string | undefined>,
  rutaEnv?: string
): ConfigPuente {
  const dirActual = dirname(fileURLToPath(import.meta.url));
  const archivoEnv = rutaEnv ?? resolve(dirActual, '.env');
  const desdeArchivo = !envExterno && existsSync(archivoEnv)
    ? parsearEnv(readFileSync(archivoEnv, 'utf8'))
    : {};
  const fuente: Record<string, string | undefined> = envExterno ?? {
    ...desdeArchivo,
    ...process.env,
  };

  const supabaseUrl = (fuente.SUPABASE_URL ?? '').trim();
  const supabaseServiceRoleKey = (fuente.SUPABASE_SERVICE_ROLE_KEY ?? '').trim();
  const fiberUrlCruda = (fuente.FIBER_URL ?? 'http://127.0.0.1:4327').trim();
  const fiberDir = (
    fuente.FIBER_DIR ?? resolve(dirActual, '../../../ORCHESTOR_MVP_REAL_001')
  ).trim();
  const manifestPlantilla = (
    fuente.MANIFEST_PLANTILLA ??
    resolve(dirActual, '../../../ORCHESTOR_MVP_REAL_001/evidence-mvp-real/E2E_MANIFEST_006.json')
  ).trim();

  if (!supabaseUrl) throw new Error('Falta SUPABASE_URL en puente/.env.');
  if (!URL.canParse(supabaseUrl) || new URL(supabaseUrl).protocol !== 'https:') {
    throw new Error('SUPABASE_URL debe usar HTTPS.');
  }
  if (!supabaseServiceRoleKey) throw new Error('Falta SUPABASE_SERVICE_ROLE_KEY en puente/.env.');

  const fiberUrl = validarUrlLoopback(fiberUrlCruda);
  const intervaloMs = Number(fuente.PUENTE_INTERVALO_MS ?? 5000);

  return {
    supabaseUrl,
    supabaseServiceRoleKey,
    fiberUrl,
    fiberDir,
    manifestPlantilla,
    intervaloMs: Number.isFinite(intervaloMs) && intervaloMs >= 1000 ? intervaloMs : 5000,
  };
}

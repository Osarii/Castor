// Punto de entrada principal del servicio puente Quimera → Fiber.
// Ejecutar con: bun run puente (o bun puente/main.ts)
import { createClient } from '@supabase/supabase-js';
import { cargarConfigPuente } from './config';
import { ClienteFiber } from './fiber';
import { crearRepositorioSupabase, iniciarCicloPuente } from './ciclo';

const logger = {
  info: (msg: string) => {
    const hora = new Date().toLocaleTimeString('es');
    console.log(`[${hora}] [PUENTE] ${msg}`);
  },
  warn: (msg: string) => {
    const hora = new Date().toLocaleTimeString('es');
    console.warn(`[${hora}] [PUENTE:AVISO] ${msg}`);
  },
  error: (msg: string, err?: unknown) => {
    const hora = new Date().toLocaleTimeString('es');
    console.error(`[${hora}] [PUENTE:ERROR] ${msg}`, err ?? '');
  },
};

async function main() {
  logger.info('Iniciando servicio puente Quimera → Fiber...');

  let config;
  try {
    config = cargarConfigPuente();
  } catch (err) {
    logger.error('Error de configuración:', err instanceof Error ? err.message : String(err));
    process.exit(1);
  }

  // Comprobación de seguridad: registrar parámetros públicos sin filtrar jamás las claves.
  logger.info(`Supabase URL: ${config.supabaseUrl}`);
  logger.info(`Fiber URL (loopback): ${config.fiberUrl}`);
  logger.info(`Intervalo de sondeo: ${config.intervaloMs} ms`);

  const supabase = createClient(config.supabaseUrl, config.supabaseServiceRoleKey, {
    auth: { persistSession: false, autoRefreshToken: false },
  });

  const repo = crearRepositorioSupabase(supabase);
  const fiber = new ClienteFiber(config.fiberUrl, config.fiberDir);

  const controlador = iniciarCicloPuente({
    repo,
    fiber,
    intervaloMs: config.intervaloMs,
    manifestPlantilla: config.manifestPlantilla,
    alError: (err) => logger.error('Error en ciclo:', err),
  });
  logger.info('Puente listo. Esperando lanzamientos pendientes...');

  const apagar = () => {
    logger.info('Señal de terminación recibida. Deteniendo puente...');
    controlador.detener();
    process.exit(0);
  };

  process.on('SIGINT', apagar);
  process.on('SIGTERM', apagar);
}

void main();

// Edge Function de Supabase (Deno): recepción y validación de reportes públicos para «Escucha».
// Variables automáticas inyectadas por Supabase: SUPABASE_URL y SUPABASE_SERVICE_ROLE_KEY.
// Variable opcional de entorno: CASTOR_RECEPTOR_FDE_ID (UUID del FDE que recibe reportes públicos).
import { createClient } from 'https://esm.sh/@supabase/supabase-js@2';

const CORS = {
  'Access-Control-Allow-Origin': '*',
  'Access-Control-Allow-Methods': 'GET, POST, OPTIONS',
  'Access-Control-Allow-Headers': 'authorization, x-client-info, apikey, content-type',
};

// Límites de seguridad alineados con escucha.rs y cambios-08.sql
const LIMITE_INTENTOS_IP = 10;
const VENTANA_MS = 600_000; // 10 minutos
const MAX_ADJUNTOS = 3;
const MAX_BYTES_TOTAL = 3 * 1024 * 1024; // 3 MiB
const MAX_DIMENSION = 4096;
const MAX_MEMORIA_IMAGEN = 64 * 1024 * 1024; // 64 MiB

const MIMES_PERMITIDOS = new Set(['image/png', 'image/jpeg', 'image/webp', 'text/plain']);
const TIPOS_VALIDOS = new Set(['bug', 'recomendacion', 'experiencia']);

// Registro en memoria de peticiones recientes por IP
const historialPorIp = new Map<string, number[]>();

function responder(estado: number, cuerpo: Record<string, unknown>) {
  return new Response(JSON.stringify(cuerpo), {
    status: estado,
    headers: { ...CORS, 'Content-Type': 'application/json; charset=utf-8' },
  });
}

function ipCliente(req: Request): string {
  const fwd = req.headers.get('x-forwarded-for');
  if (fwd) return fwd.split(',')[0].trim();
  return req.headers.get('x-real-ip') ?? 'desconocido';
}

function estaLimitadoEnMemoria(ip: string): boolean {
  const ahora = Date.now();
  const recientes = (historialPorIp.get(ip) ?? []).filter((t) => ahora - t < VENTANA_MS);
  historialPorIp.set(ip, recientes);
  return recientes.length >= LIMITE_INTENTOS_IP;
}

function registrarIntentoEnMemoria(ip: string) {
  const ahora = Date.now();
  const recientes = (historialPorIp.get(ip) ?? []).filter((t) => ahora - t < VENTANA_MS);
  recientes.push(ahora);
  historialPorIp.set(ip, recientes);
}

function tieneControlChars(s: string): boolean {
  return /[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]/.test(s);
}

function validarTexto(
  valor: unknown,
  nombre: string,
  min: number,
  max: number,
  obligatorio: boolean,
): { error?: string; valor: string } {
  if (valor === undefined || valor === null || valor === '') {
    if (obligatorio) {
      return { error: `El campo «${nombre}» es obligatorio.`, valor: '' };
    }
    return { valor: '' };
  }
  if (typeof valor !== 'string') {
    return { error: `El campo «${nombre}» debe ser una cadena de texto.`, valor: '' };
  }
  const s = valor.trim();
  if (obligatorio && s.length < min) {
    return { error: `El campo «${nombre}» debe tener al menos ${min} caracteres.`, valor: '' };
  }
  if (s.length > max) {
    return { error: `El campo «${nombre}» no debe superar los ${max} caracteres.`, valor: '' };
  }
  if (tieneControlChars(s)) {
    return { error: `El campo «${nombre}» contiene caracteres de control no permitidos.`, valor: '' };
  }
  return { valor: s };
}

function decodificarBase64(base64: string): Uint8Array {
  const limpio = base64.replace(/\s+/g, '');
  const binario = atob(limpio);
  const len = binario.length;
  const bytes = new Uint8Array(len);
  for (let i = 0; i < len; i++) {
    bytes[i] = binario.charCodeAt(i);
  }
  return bytes;
}

function dimensionesPng(bytes: Uint8Array): { ancho: number; alto: number } {
  if (bytes.length < 24) throw new Error('Cabecera PNG incompleta.');
  const firmaPng = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
  for (let i = 0; i < 8; i++) {
    if (bytes[i] !== firmaPng[i]) throw new Error('Firma PNG inválida.');
  }
  if (bytes[12] !== 0x49 || bytes[13] !== 0x48 || bytes[14] !== 0x44 || bytes[15] !== 0x52) {
    throw new Error('Chunk IHDR no encontrado en PNG.');
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const ancho = view.getUint32(16, false);
  const alto = view.getUint32(20, false);
  return { ancho, alto };
}

function dimensionesJpeg(bytes: Uint8Array): { ancho: number; alto: number } {
  if (bytes.length < 4 || bytes[0] !== 0xff || bytes[1] !== 0xd8 || bytes[2] !== 0xff) {
    throw new Error('Cabecera JPEG no reconocida.');
  }
  let i = 2;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  while (i + 8 < bytes.length) {
    if (bytes[i] !== 0xff) {
      i++;
      continue;
    }
    const marker = bytes[i + 1];
    // Marcadores SOF0..SOF3, SOF5..SOF7, SOF9..SOF11, SOF13..SOF15
    if (
      (marker >= 0xc0 && marker <= 0xc3) ||
      (marker >= 0xc5 && marker <= 0xc7) ||
      (marker >= 0xc9 && marker <= 0xcb) ||
      (marker >= 0xcd && marker <= 0xcf)
    ) {
      const alto = view.getUint16(i + 5, false);
      const ancho = view.getUint16(i + 7, false);
      return { ancho, alto };
    }
    const longitud = view.getUint16(i + 2, false);
    if (longitud < 2) break;
    i += 2 + longitud;
  }
  throw new Error('No se pudieron leer las dimensiones del archivo JPEG.');
}

function dimensionesWebp(bytes: Uint8Array): { ancho: number; alto: number } {
  if (bytes.length < 16) throw new Error('Cabecera WebP incompleta.');
  const riff = String.fromCharCode(bytes[0], bytes[1], bytes[2], bytes[3]);
  const webp = String.fromCharCode(bytes[8], bytes[9], bytes[10], bytes[11]);
  if (riff !== 'RIFF' || webp !== 'WEBP') throw new Error('Cabecera WebP inválida.');

  const tipoChunk = String.fromCharCode(bytes[12], bytes[13], bytes[14], bytes[15]);
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);

  if (tipoChunk === 'VP8 ') {
    if (bytes.length < 30 || bytes[23] !== 0x9d || bytes[24] !== 0x01 || bytes[25] !== 0x2a) {
      throw new Error('Cabecera VP8 con pérdidas inválida.');
    }
    const ancho = view.getUint16(26, true) & 0x3fff;
    const alto = view.getUint16(28, true) & 0x3fff;
    return { ancho, alto };
  }
  if (tipoChunk === 'VP8L') {
    if (bytes.length < 25 || bytes[20] !== 0x2f) {
      throw new Error('Cabecera VP8L sin pérdidas inválida.');
    }
    const b1 = bytes[21];
    const b2 = bytes[22];
    const b3 = bytes[23];
    const b4 = bytes[24];
    const ancho = 1 + (((b2 & 0x3f) << 8) | b1);
    const alto = 1 + (((b4 & 0x0f) << 10) | (b3 << 2) | ((b2 & 0xc0) >> 6));
    return { ancho, alto };
  }
  if (tipoChunk === 'VP8X') {
    if (bytes.length < 30) throw new Error('Cabecera VP8X extendida truncada.');
    const ancho = 1 + (bytes[24] | (bytes[25] << 8) | (bytes[26] << 16));
    const alto = 1 + (bytes[27] | (bytes[28] << 8) | (bytes[29] << 16));
    return { ancho, alto };
  }
  throw new Error('Formato WebP no reconocido.');
}

interface AdjuntoValidado {
  id: string;
  nombre: string;
  mime: string;
  datos: string;
  tamano: number;
}

function validarAdjuntos(lista: unknown): { error?: string; adjuntos: AdjuntoValidado[] } {
  if (!lista) return { adjuntos: [] };
  if (!Array.isArray(lista)) {
    return { error: 'El campo de adjuntos debe ser una lista.', adjuntos: [] };
  }
  if (lista.length > MAX_ADJUNTOS) {
    return { error: `Se admite un máximo de ${MAX_ADJUNTOS} adjuntos por reporte.`, adjuntos: [] };
  }

  let bytesTotales = 0;
  const idsVistos = new Set<string>();
  const resultado: AdjuntoValidado[] = [];

  for (const item of lista) {
    if (typeof item !== 'object' || item === null) {
      return { error: 'Elemento de adjunto inválido.', adjuntos: [] };
    }
    const raw = item as Record<string, unknown>;
    const nombreRaw = typeof raw.nombre === 'string' ? raw.nombre : typeof raw.name === 'string' ? raw.name : '';
    const mimeRaw = typeof raw.mime === 'string' ? raw.mime : '';
    const datosRaw = typeof raw.datos === 'string' ? raw.datos : typeof raw.data === 'string' ? raw.data : '';
    const idRaw = typeof raw.id === 'string' && raw.id.trim() ? raw.id.trim() : crypto.randomUUID();

    const nombre = nombreRaw.trim();
    if (!nombre || nombre.length > 160) {
      return { error: 'El nombre del adjunto debe tener entre 1 y 160 caracteres.', adjuntos: [] };
    }
    if (nombre.includes('/') || nombre.includes('\\')) {
      return { error: 'El nombre de archivo no debe contener barras ni separadores.', adjuntos: [] };
    }

    const mime = mimeRaw.trim().toLowerCase();
    if (!MIMES_PERMITIDOS.has(mime)) {
      return { error: `Tipo MIME no admitido: ${mime}. Solo PNG, JPEG, WebP y text/plain.`, adjuntos: [] };
    }

    if (idsVistos.has(idRaw)) {
      return { error: 'Identificadores de adjuntos duplicados.', adjuntos: [] };
    }
    idsVistos.add(idRaw);

    let bytes: Uint8Array;
    try {
      bytes = decodificarBase64(datosRaw);
    } catch {
      return { error: `Contenido en Base64 inválido para el archivo ${nombre}.`, adjuntos: [] };
    }

    if (bytes.length === 0) {
      return { error: `El archivo ${nombre} está vacío.`, adjuntos: [] };
    }

    bytesTotales += bytes.length;
    if (bytesTotales > MAX_BYTES_TOTAL) {
      return { error: 'El tamaño total de los adjuntos excede el límite de 3 MiB.', adjuntos: [] };
    }

    let ancho: number | null = null;
    let alto: number | null = null;

    try {
      if (mime === 'image/png') {
        const dim = dimensionesPng(bytes);
        ancho = dim.ancho;
        alto = dim.alto;
      } else if (mime === 'image/jpeg') {
        if (bytes[bytes.length - 2] !== 0xff || bytes[bytes.length - 1] !== 0xd9) {
          return { error: `El archivo ${nombre} no es un JPEG completo.`, adjuntos: [] };
        }
        const dim = dimensionesJpeg(bytes);
        ancho = dim.ancho;
        alto = dim.alto;
      } else if (mime === 'image/webp') {
        const dim = dimensionesWebp(bytes);
        ancho = dim.ancho;
        alto = dim.alto;
      } else if (mime === 'text/plain') {
        const decoder = new TextDecoder('utf-8', { fatal: true });
        const texto = decoder.decode(bytes);
        if (texto.includes('\0')) {
          return { error: `El archivo de texto ${nombre} contiene caracteres nulos no permitidos.`, adjuntos: [] };
        }
      }
    } catch (e) {
      const msg = e instanceof Error ? e.message : 'Error al analizar archivo';
      return { error: `${nombre}: ${msg}`, adjuntos: [] };
    }

    if (ancho !== null && alto !== null) {
      if (ancho <= 0 || alto <= 0 || ancho > MAX_DIMENSION || alto > MAX_DIMENSION) {
        return {
          error: `Las dimensiones de ${nombre} (${ancho} × ${alto}) exceden el límite máximo de ${MAX_DIMENSION} × ${MAX_DIMENSION} px.`,
          adjuntos: [],
        };
      }
      const memoria = ancho * alto * 4;
      if (memoria > MAX_MEMORIA_IMAGEN) {
        return {
          error: `La imagen ${nombre} requiere demasiada memoria estimada de descompresión (${memoria} bytes).`,
          adjuntos: [],
        };
      }
    }

    resultado.push({
      id: idRaw,
      nombre,
      mime,
      datos: datosRaw.trim(),
      tamano: bytes.length,
    });
  }

  return { adjuntos: resultado };
}

async function calcularSha256Hex(cadena: string): Promise<string> {
  const data = new TextEncoder().encode(cadena);
  const hashBuffer = await crypto.subtle.digest('SHA-256', data);
  const hashArray = Array.from(new Uint8Array(hashBuffer));
  return hashArray.map((b) => b.toString(16).padStart(2, '0')).join('');
}

function generarClaveAleatoria(): string {
  const bytes = new Uint8Array(32);
  crypto.getRandomValues(bytes);
  return Array.from(bytes).map((b) => b.toString(16).padStart(2, '0')).join('');
}

Deno.serve(async (req: Request) => {
  if (req.method === 'OPTIONS') {
    return new Response(null, { status: 204, headers: CORS });
  }
  if (req.method !== 'POST') {
    return responder(405, { error: 'Método no permitido. Solo se admite POST.' });
  }

  const ip = ipCliente(req);

  // 1. Control de ritmo local en memoria
  if (estaLimitadoEnMemoria(ip)) {
    return responder(429, {
      error: 'Demasiadas solicitudes desde este origen. Por favor espera diez minutos antes de volver a intentar.',
    });
  }

  // 2. Lectura y validación básica del cuerpo JSON
  let body: Record<string, unknown>;
  try {
    body = (await req.json()) as Record<string, unknown>;
    if (!body || typeof body !== 'object') {
      registrarIntentoEnMemoria(ip);
      return responder(400, { error: 'Se requiere un objeto JSON válido.' });
    }
  } catch {
    registrarIntentoEnMemoria(ip);
    return responder(400, { error: 'El cuerpo de la solicitud no es un JSON válido.' });
  }

  // Validación de tipo de reporte
  const kindRaw = typeof body.kind === 'string' ? body.kind.trim().toLowerCase() : 'bug';
  if (!TIPOS_VALIDOS.has(kindRaw)) {
    registrarIntentoEnMemoria(ip);
    return responder(400, { error: 'Tipo de reporte inválido. Debe ser: bug, recomendacion o experiencia.' });
  }

  // Validación de campos según esquema cambios-08.sql
  const vTitle = validarTexto(body.title, 'Título', 1, 160, true);
  if (vTitle.error) {
    registrarIntentoEnMemoria(ip);
    return responder(400, { error: vTitle.error });
  }

  const vDesc = validarTexto(body.description, 'Descripción', 1, 5000, true);
  if (vDesc.error) {
    registrarIntentoEnMemoria(ip);
    return responder(400, { error: vDesc.error });
  }

  const vSteps = validarTexto(body.steps, 'Pasos para reproducir', 0, 5000, false);
  if (vSteps.error) return responder(400, { error: vSteps.error });

  const vExpected = validarTexto(body.expected, 'Resultado esperado', 0, 3000, false);
  if (vExpected.error) return responder(400, { error: vExpected.error });

  const vVersion = validarTexto(body.version, 'Versión', 0, 80, false);
  if (vVersion.error) return responder(400, { error: vVersion.error });

  const vPlatform = validarTexto(body.platform, 'Plataforma', 0, 80, false);
  if (vPlatform.error) return responder(400, { error: vPlatform.error });

  const vName = validarTexto(body.name, 'Nombre de contacto', 0, 80, false);
  if (vName.error) return responder(400, { error: vName.error });

  const vEmail = validarTexto(body.email, 'Correo electrónico', 0, 120, false);
  if (vEmail.error) return responder(400, { error: vEmail.error });

  const consent = Boolean(body.consent);

  // Validación rigurosa de adjuntos
  const listaAdjuntos = body.adjuntos ?? body.attachments;
  const vAdjuntos = validarAdjuntos(listaAdjuntos);
  if (vAdjuntos.error) {
    registrarIntentoEnMemoria(ip);
    return responder(400, { error: vAdjuntos.error });
  }

  // 3. Inicialización del cliente Supabase con service_role
  const url = Deno.env.get('SUPABASE_URL');
  const serviceKey = Deno.env.get('SUPABASE_SERVICE_ROLE_KEY');
  if (!url || !serviceKey) {
    return responder(500, { error: 'Falta la configuración interna de Supabase (SUPABASE_URL / SERVICE_ROLE_KEY).' });
  }

  const admin = createClient(url, serviceKey, {
    auth: { autoRefreshToken: false, persistSession: false },
  });

  // 4. Control de ritmo persistente en base de datos si la función existe (cambios-09)
  try {
    const { data: permitido, error: errRpc } = await admin.rpc('verificar_y_registrar_limite_escucha', {
      p_origen: ip,
      p_max_intentos: LIMITE_INTENTOS_IP,
      p_ventana_seg: 600,
    });
    if (!errRpc && permitido === false) {
      registrarIntentoEnMemoria(ip);
      return responder(429, {
        error: 'Demasiadas solicitudes registradas para este origen. Espera diez minutos.',
      });
    }
  } catch {
    // Si la migración cambios-09 aún no está aplicada, el control en memoria ya actuó arriba
  }

  // 5. Determinación del FDE receptor
  let receptorFdeId: string | null = null;

  // Opción A: variable de entorno explícita
  const envFde = Deno.env.get('CASTOR_RECEPTOR_FDE_ID') || Deno.env.get('FDE_RECEPTOR_ID');
  if (envFde && /^[0-9a-fA-F-]{36}$/.test(envFde)) {
    const { data: fdePerfil } = await admin
      .from('perfiles')
      .select('id')
      .eq('id', envFde)
      .eq('rol', 'fde')
      .maybeSingle();
    if (fdePerfil?.id) {
      receptorFdeId = fdePerfil.id;
    }
  }

  // Opción B: configuración en tabla escucha_configuracion (cambios-09)
  if (!receptorFdeId) {
    try {
      const { data: configRow } = await admin
        .from('escucha_configuracion')
        .select('valor')
        .eq('clave', 'fde_receptor_predeterminado')
        .maybeSingle();
      if (configRow?.valor && /^[0-9a-fA-F-]{36}$/.test(configRow.valor)) {
        receptorFdeId = configRow.valor;
      }
    } catch {
      // Ignorar si la tabla no existe
    }
  }

  // Opción C: primer FDE registrado en perfiles
  if (!receptorFdeId) {
    const { data: primerFde } = await admin
      .from('perfiles')
      .select('id')
      .eq('rol', 'fde')
      .order('creado', { ascending: true })
      .limit(1)
      .maybeSingle();
    if (primerFde?.id) {
      receptorFdeId = primerFde.id;
    }
  }

  // 6. Generación criptográfica de clave y hash
  const tokenPrivado = generarClaveAleatoria();
  const hashSha256 = await calcularSha256Hex(tokenPrivado);

  const ahoraIso = new Date().toISOString();

  // 7. Inserción atómica del reporte en escucha_reportes
  const { data: reporteCreado, error: errInsert } = await admin
    .from('escucha_reportes')
    .insert({
      fde_id: receptorFdeId,
      kind: kindRaw,
      title: vTitle.valor,
      description: vDesc.valor,
      steps: vSteps.valor,
      expected: vExpected.valor,
      version: vVersion.valor,
      platform: vPlatform.valor,
      name: vName.valor,
      email: vEmail.valor,
      consent,
      status: 'nuevo',
      priority: 'media',
      notes: '',
      tracking_hash: hashSha256,
      history: [{ status: 'nuevo', at: ahoraIso }],
    })
    .select('id')
    .single();

  if (errInsert || !reporteCreado) {
    console.error('Error al insertar reporte en Supabase:', errInsert);
    return responder(500, { error: 'No se pudo guardar el reporte en el servidor.' });
  }

  const reporteId = reporteCreado.id;

  // 8. Inserción de adjuntos validados (si los hay)
  if (vAdjuntos.adjuntos.length > 0) {
    const filasAdj = vAdjuntos.adjuntos.map((a) => ({
      id: a.id,
      reporte_id: reporteId,
      nombre: a.nombre,
      mime: a.mime,
      datos: a.datos,
      tamano: a.tamano,
    }));

    const { error: errAdj } = await admin.from('escucha_adjuntos').insert(filasAdj);
    if (errAdj) {
      console.error('Aviso: error al insertar adjuntos de reporte:', errAdj);
    }
  }

  // 9. Registro de auditoría
  await admin.from('escucha_auditoria').insert({
    fde_id: receptorFdeId,
    reporte_id: reporteId,
    accion: 'create_report',
    detalle: `Reporte público recibido desde ${ip}: «${vTitle.valor}»`,
  });

  registrarIntentoEnMemoria(ip);

  // 10. Respuesta exitosa con el id y la clave privada de seguimiento (mostrada una sola vez)
  return responder(201, {
    id: reporteId,
    tracking_token: tokenPrivado,
  });
});

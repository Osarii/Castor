// Servicio cliente para el portal público de reportes «Quimera · Escucha».
// Permite que cualquier usuario envíe un reporte validado hacia la Edge Function «recibir-reporte»
// y consulte el avance de su reporte mediante la clave privada y la función RPC de Supabase.

import { supabase } from '$lib/supabase';
import {
  consultarSeguimientoRpc,
  descargarArchivo,
  ETIQUETAS_ESTADO,
  ETIQUETAS_TIPO,
  leerArchivoParaAdjunto,
  MAX_ADJUNTOS,
  MAX_BYTES_TOTAL,
  MIMES_PERMITIDOS,
  parsearComprobante,
  type ComprobanteSeguimiento,
  type EstadoReporte,
  type HistorialEstado,
  type ReporteSeguimientoPublico,
  type TipoReporte,
} from './escuchaComun';

export {
  ETIQUETAS_ESTADO,
  ETIQUETAS_TIPO,
  leerArchivoParaAdjunto,
  MAX_ADJUNTOS,
  MAX_BYTES_TOTAL,
  MIMES_PERMITIDOS,
  parsearComprobante,
  type ComprobanteSeguimiento,
  type EstadoReporte,
  type HistorialEstado,
  type ReporteSeguimientoPublico,
  type TipoReporte,
};

export interface AdjuntoPublicoEntrada {
  id?: string;
  nombre: string;
  mime: string;
  datos: string; // Base64
  tamano: number;
}

export interface DatosReportePublico {
  kind: TipoReporte;
  title: string;
  description: string;
  steps?: string;
  expected?: string;
  version?: string;
  platform?: string;
  name?: string;
  email?: string;
  consent?: boolean;
  attachments?: AdjuntoPublicoEntrada[];
}

function tieneCaracteresDeControl(s: string): boolean {
  return /[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]/.test(s);
}

/** Valida los campos textuales del reporte público según las restricciones del esquema. */
export function validarDatosReportePublico(datos: Partial<DatosReportePublico>): { valido: boolean; error?: string } {
  if (!datos.title || !datos.title.trim()) {
    return { valido: false, error: 'El título del reporte es obligatorio.' };
  }
  const tit = datos.title.trim();
  if (tit.length > 160) {
    return { valido: false, error: 'El título no debe superar los 160 caracteres.' };
  }
  if (tieneCaracteresDeControl(tit)) {
    return { valido: false, error: 'El título contiene caracteres de control no permitidos.' };
  }

  if (!datos.description || !datos.description.trim()) {
    return { valido: false, error: 'La descripción del reporte es obligatoria.' };
  }
  const desc = datos.description.trim();
  if (desc.length > 5000) {
    return { valido: false, error: 'La descripción no debe superar los 5000 caracteres.' };
  }
  if (tieneCaracteresDeControl(desc)) {
    return { valido: false, error: 'La descripción contiene caracteres de control no permitidos.' };
  }

  if (datos.steps && datos.steps.trim().length > 5000) {
    return { valido: false, error: 'Los pasos para reproducir no deben superar los 5000 caracteres.' };
  }
  if (datos.steps && tieneCaracteresDeControl(datos.steps)) {
    return { valido: false, error: 'Los pasos contienen caracteres de control no permitidos.' };
  }

  if (datos.expected && datos.expected.trim().length > 3000) {
    return { valido: false, error: 'El resultado esperado no debe superar los 3000 caracteres.' };
  }
  if (datos.expected && tieneCaracteresDeControl(datos.expected)) {
    return { valido: false, error: 'El resultado esperado contiene caracteres de control no permitidos.' };
  }

  if (datos.version && datos.version.trim().length > 80) {
    return { valido: false, error: 'La versión no debe superar los 80 caracteres.' };
  }
  if (datos.platform && datos.platform.trim().length > 80) {
    return { valido: false, error: 'La plataforma no debe superar los 80 caracteres.' };
  }
  if (datos.name && datos.name.trim().length > 80) {
    return { valido: false, error: 'El nombre de contacto no debe superar los 80 caracteres.' };
  }
  if (datos.email && datos.email.trim().length > 120) {
    return { valido: false, error: 'El correo electrónico no debe superar los 120 caracteres.' };
  }

  if (datos.kind && !['bug', 'recomendacion', 'experiencia'].includes(datos.kind)) {
    return { valido: false, error: 'Tipo de reporte inválido.' };
  }

  return { valido: true };
}

/** Valida la lista de archivos adjuntos antes del envío. */
export function validarAdjuntosPublicos(adjuntos: AdjuntoPublicoEntrada[]): { valido: boolean; error?: string } {
  if (!adjuntos || adjuntos.length === 0) return { valido: true };
  if (adjuntos.length > MAX_ADJUNTOS) {
    return { valido: false, error: `Se admite un máximo de ${MAX_ADJUNTOS} archivos adjuntos.` };
  }

  let totalBytes = 0;
  for (const a of adjuntos) {
    const nombre = (a.nombre || '').trim();
    if (!nombre || nombre.length > 160) {
      return { valido: false, error: 'El nombre del archivo debe tener entre 1 y 160 caracteres.' };
    }
    if (nombre.includes('/') || nombre.includes('\\')) {
      return { valido: false, error: 'El nombre de archivo no debe contener barras ni separadores.' };
    }

    const mime = (a.mime || '').trim().toLowerCase();
    if (!MIMES_PERMITIDOS.includes(mime)) {
      return { valido: false, error: `Tipo de archivo no permitido (${mime}). Solo PNG, JPEG, WebP y texto plano.` };
    }

    if (a.tamano <= 0) {
      return { valido: false, error: `El archivo ${nombre} está vacío.` };
    }

    totalBytes += a.tamano;
    if (totalBytes > MAX_BYTES_TOTAL) {
      return { valido: false, error: 'El tamaño combinado de los adjuntos excede los 3 MiB.' };
    }
  }

  return { valido: true };
}

/** Descarga el comprobante JSON en el dispositivo del usuario. */
export function descargarComprobante(comprobante: ComprobanteSeguimiento): void {
  descargarArchivo(`quimera-comprobante-${comprobante.id.slice(0, 8)}.json`, comprobante);
}

let clientePersonalizado: unknown = null;

/** Permite inyectar un cliente de prueba en entornos de test sin variables de entorno. */
export function configurarClienteEscuchaPublico(cliente: unknown) {
  clientePersonalizado = cliente;
}

function clienteDb(): NonNullable<typeof supabase> {
  if (clientePersonalizado) return clientePersonalizado as NonNullable<typeof supabase>;
  if (!supabase) throw new Error('Falta configurar Supabase en el entorno.');
  return supabase;
}

export const servicioEscuchaPublico = {
  /**
   * Envía un reporte nuevo a la Edge Function «recibir-reporte» de Supabase.
   * Devuelve el identificador único y la clave privada de seguimiento (se entrega una sola vez).
   */
  async enviarReporte(datos: DatosReportePublico): Promise<ComprobanteSeguimiento> {
    const vDatos = validarDatosReportePublico(datos);
    if (!vDatos.valido) throw new Error(vDatos.error);

    if (datos.attachments && datos.attachments.length > 0) {
      const vAdj = validarAdjuntosPublicos(datos.attachments);
      if (!vAdj.valido) throw new Error(vAdj.error);
    }

    const payload = {
      kind: datos.kind || 'bug',
      title: datos.title.trim(),
      description: datos.description.trim(),
      steps: (datos.steps || '').trim(),
      expected: (datos.expected || '').trim(),
      version: (datos.version || '').trim(),
      platform: (datos.platform || '').trim(),
      name: (datos.name || '').trim(),
      email: (datos.email || '').trim(),
      consent: Boolean(datos.consent),
      attachments: (datos.attachments || []).map((a) => ({
        id: a.id || crypto.randomUUID(),
        nombre: a.nombre,
        mime: a.mime,
        datos: a.datos,
        tamano: a.tamano,
      })),
    };

    const db = clienteDb();

    // Invocación de la Edge Function recibir-reporte
    const { data, error } = await db.functions.invoke<{
      id?: string;
      tracking_token?: string;
      error?: string;
    }>('recibir-reporte', {
      body: payload,
    });

    if (error || !data?.id || !data?.tracking_token) {
      const mensaje = data?.error || error?.message || 'No se pudo enviar el reporte a la función de recepción.';
      throw new Error(mensaje);
    }

    return {
      id: data.id,
      tracking_token: data.tracking_token,
    };
  },

  /**
   * Consulta el estado de seguimiento público reutilizando la función RPC
   * `consultar_seguimiento_escucha(p_reporte_id, p_clave)` con el token en texto claro
   * para calcular el hash SHA-256 en la base de datos de forma segura.
   */
  async consultarSeguimiento(id: string, clavePrivada: string): Promise<ReporteSeguimientoPublico> {
    const idLimpio = id.trim();
    const claveLimpia = clavePrivada.trim();

    if (!idLimpio || !/^[a-f0-9-]{36}$/i.test(idLimpio)) {
      throw new Error('El identificador de reporte debe ser un UUID válido.');
    }
    if (!claveLimpia || claveLimpia.length < 16) {
      throw new Error('La clave privada de seguimiento debe ser válida.');
    }

    return consultarSeguimientoRpc(
      clienteDb(),
      idLimpio,
      claveLimpia,
      'No se encontró ningún reporte con esa referencia y clave privada.',
    );
  },
};

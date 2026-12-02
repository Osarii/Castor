// Tipos, constantes y utilidades compartidas entre el módulo interno «Escucha»
// y el portal público «EscuchaPublico».

export type TipoReporte = 'bug' | 'recomendacion' | 'experiencia';
export type EstadoReporte = 'nuevo' | 'en_revision' | 'planificado' | 'resuelto' | 'cerrado';

export interface HistorialEstado {
  status: EstadoReporte;
  at: string;
}

export interface ComprobanteSeguimiento {
  id: string;
  tracking_token: string;
}

export interface ReporteSeguimientoPublico {
  id: string;
  title: string;
  kind: TipoReporte;
  status: EstadoReporte;
  history: HistorialEstado[];
  creado: string;
  actualizado: string;
}

export interface AdjuntoBase {
  id: string;
  nombre: string;
  mime: string;
  datos: string; // Base64
  tamano: number;
}

export const ETIQUETAS_ESTADO: Record<EstadoReporte, string> = {
  nuevo: 'Nuevo',
  en_revision: 'En revisión',
  planificado: 'Planificado',
  resuelto: 'Resuelto',
  cerrado: 'Cerrado',
};

export const ETIQUETAS_TIPO: Record<TipoReporte, string> = {
  bug: 'Error de software',
  recomendacion: 'Idea o mejora',
  experiencia: 'Experiencia de uso',
};

export const MIMES_PERMITIDOS = ['image/png', 'image/jpeg', 'image/webp', 'text/plain'];
export const MAX_ADJUNTOS = 3;
export const MAX_BYTES_TOTAL = 3 * 1024 * 1024; // 3 MiB

/** Parsea e inspecciona el archivo JSON de un comprobante de seguimiento. */
export function parsearComprobante(texto: string): ComprobanteSeguimiento {
  if (new TextEncoder().encode(texto).length > 4096) {
    throw new Error('El comprobante es demasiado grande.');
  }
  let data: Record<string, unknown>;
  try {
    data = JSON.parse(texto);
  } catch {
    throw new Error('El comprobante no es un archivo JSON válido.');
  }
  const id = typeof data?.id === 'string' ? data.id.trim() : '';
  const token = typeof data?.tracking_token === 'string' ? data.tracking_token.trim() : '';
  if (!/^[a-f0-9-]{36}$/i.test(id) || !/^[a-f0-9]{64}$/i.test(token)) {
    throw new Error('El comprobante no contiene una referencia y una clave válidas.');
  }
  return { id, tracking_token: token };
}

/** Construye un Blob preservando bytes binarios o serializando objetos como JSON. */
export function crearBlobDescarga(datos: unknown, mime = 'application/json'): Blob {
  const contenido: BlobPart =
    datos instanceof Uint8Array
      ? new Uint8Array(datos)
      : datos instanceof ArrayBuffer || datos instanceof Blob || typeof datos === 'string'
        ? datos
        : JSON.stringify(datos, null, 2);
  return new Blob([contenido], { type: mime });
}

/** Descarga un archivo binario, de texto o JSON en el equipo. */
export function descargarArchivo(nombre: string, datos: unknown, mime = 'application/json'): void {
  if (typeof window === 'undefined') return;
  const blob = crearBlobDescarga(datos, mime);
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = nombre;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** Lee un objeto File del navegador y lo convierte a estructura base64 para adjunto. */
export async function leerArchivoParaAdjunto(file: File): Promise<AdjuntoBase> {
  const mime = /\.(txt|log)$/i.test(file.name) ? 'text/plain' : file.type;
  if (!MIMES_PERMITIDOS.includes(mime)) {
    throw new Error(`Tipo de archivo no admitido: ${file.name}. Solo PNG, JPEG, WebP y texto UTF-8.`);
  }

  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const res = typeof reader.result === 'string' ? reader.result : '';
      const partes = res.split(',');
      const base64 = partes.length > 1 ? partes[1] : res;
      resolve({
        id: crypto.randomUUID(),
        nombre: file.name,
        mime,
        datos: base64,
        tamano: file.size,
      });
    };
    reader.onerror = () => reject(new Error(`No se pudo leer el archivo ${file.name}.`));
    reader.onabort = () => reject(new Error(`Lectura cancelada para ${file.name}.`));
    reader.readAsDataURL(file);
  });
}

export interface ClienteRpcEscucha {
  rpc(
    fn: string,
    args: { p_reporte_id: string; p_clave: string },
  ): PromiseLike<{ data: unknown; error: { message?: string } | null }>;
}

/** Consulta el estado de seguimiento mediante la RPC `consultar_seguimiento_escucha`. */
export async function consultarSeguimientoRpc(
  db: ClienteRpcEscucha,
  id: string,
  clavePrivada: string,
  mensajeNoEncontrado = 'Comprobante no encontrado o clave privada incorrecta.',
): Promise<ReporteSeguimientoPublico> {
  const { data, error } = await db.rpc('consultar_seguimiento_escucha', {
    p_reporte_id: id,
    p_clave: clavePrivada.trim(),
  });

  if (error) throw new Error(error.message || 'No se pudo consultar el seguimiento.');

  const fila = (Array.isArray(data) ? data[0] : data) as Record<string, unknown> | null | undefined;
  if (!fila || typeof fila.id !== 'string') {
    throw new Error(mensajeNoEncontrado);
  }

  return {
    id: fila.id,
    title: String(fila.title ?? ''),
    kind: fila.kind as TipoReporte,
    status: fila.status as EstadoReporte,
    history: Array.isArray(fila.history) ? (fila.history as HistorialEstado[]) : [],
    creado: String(fila.creado ?? ''),
    actualizado: String(fila.actualizado ?? ''),
  };
}

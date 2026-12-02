import { isIP } from 'node:net';

export function ipCliente(req: Request): string {
  // El gateway debe añadir el salto observado al final; nunca confiar en el prefijo del cliente.
  // shortcut: identifica el último salto, revisar la cadena de proxies antes de otro despliegue.
  const ip = req.headers.get('x-forwarded-for')?.split(',').at(-1)?.trim();
  return ip && isIP(ip) ? ip.toLowerCase() : 'desconocida';
}

// El límite es por instancia y cuenta cada intento antes de empezar trabajo asíncrono.
export function limitarIntentos(maximo: number, ventanaMs: number, capacidad = 4096) {
  const ventanas = new Map<string, { vence: number; intentos: number }>();
  return (origen: string, ahora = performance.now()): boolean => {
    // Las entradas se insertan por orden de vencimiento.
    for (const [clave, ventana] of ventanas) {
      if (ventana.vence > ahora) break;
      ventanas.delete(clave);
    }
    const actual = ventanas.get(origen);
    if (actual) {
      if (actual.intentos >= maximo) return false;
      actual.intentos++;
      return true;
    }
    if (ventanas.size >= capacidad) ventanas.delete(ventanas.keys().next().value!);
    ventanas.set(origen, { vence: ahora + ventanaMs, intentos: 1 });
    return true;
  };
}

type JsonAcotado = { datos: Record<string, unknown> } | { estado: 400 | 413 };

export async function leerObjetoJson(req: Request, maxBytes: number): Promise<JsonAcotado> {
  if (!req.body) return { estado: 400 };
  if (Number(req.headers.get('content-length')) > maxBytes) {
    void req.body.cancel().catch(() => {});
    return { estado: 413 };
  }

  const lector = req.body.getReader();
  let buffer = new Uint8Array(0);
  let total = 0;
  try {
    for (;;) {
      const { done, value } = await lector.read();
      if (done) break;
      const siguiente = total + value.byteLength;
      if (siguiente > maxBytes) {
        void lector.cancel().catch(() => {});
        return { estado: 413 };
      }
      if (siguiente > buffer.length) {
        const ampliado = new Uint8Array(Math.min(maxBytes, Math.max(siguiente, 1024, buffer.length * 2)));
        ampliado.set(buffer);
        buffer = ampliado;
      }
      buffer.set(value, total);
      total = siguiente;
    }
    const texto = new TextDecoder('utf-8', { fatal: true }).decode(buffer.subarray(0, total));
    const datos: unknown = JSON.parse(texto);
    if (!datos || typeof datos !== 'object' || Array.isArray(datos)) return { estado: 400 };
    return { datos: datos as Record<string, unknown> };
  } catch {
    void lector.cancel().catch(() => {});
    return { estado: 400 };
  } finally {
    lector.releaseLock();
  }
}

// Solo las cabeceras usadas por las invocaciones actuales de Supabase Functions.
const CABECERAS = ['authorization', 'x-client-info', 'apikey', 'content-type'];
const VARIACION_CORS = ['Origin', 'Access-Control-Request-Method', 'Access-Control-Request-Headers'];

export function responderJson(status: number, cuerpo: Record<string, unknown>) {
  return Response.json(cuerpo, { status });
}

function variarPorCors(headers: Headers) {
  const existentes = (headers.get('Vary') ?? '').split(',').map((valor) => valor.trim()).filter(Boolean);
  if (existentes.includes('*')) return;

  const nombres = new Set(existentes.map((valor) => valor.toLowerCase()));
  headers.set('Vary', [
    ...existentes,
    ...VARIACION_CORS.filter((nombre) => !nombres.has(nombre.toLowerCase())),
  ].join(', '));
}

export function protegerPost(
  lista: string | undefined,
  manejar: (req: Request) => Response | Promise<Response>,
) {
  const origenes = new Set((lista ?? '').split(',').map((valor) => valor.trim())
    .filter((valor) => valor && valor !== '*' && valor !== 'null'));

  return async (req: Request): Promise<Response> => {
    const origen = req.headers.get('Origin');
    const headers = new Headers({ Vary: VARIACION_CORS.join(', ') });
    if (origen !== null && !origenes.has(origen)) {
      return new Response(null, { status: 403, headers });
    }
    if (origen !== null) headers.set('Access-Control-Allow-Origin', origen);

    if (req.method === 'OPTIONS') {
      const metodo = req.headers.get('Access-Control-Request-Method');
      const solicitadas = (req.headers.get('Access-Control-Request-Headers') ?? '')
        .split(',').map((valor) => valor.trim().toLowerCase()).filter(Boolean);
      if (origen === null || metodo !== 'POST' || solicitadas.some((valor) => !CABECERAS.includes(valor))) {
        return new Response(null, { status: 403, headers });
      }
      headers.set('Access-Control-Allow-Methods', 'POST');
      headers.set('Access-Control-Allow-Headers', CABECERAS.join(', '));
      return new Response(null, { status: 204, headers });
    }

    let respuesta: Response;
    const tipo = req.headers.get('Content-Type')?.split(';', 1)[0].trim().toLowerCase();
    if (req.method !== 'POST') {
      respuesta = responderJson(405, { error: 'Método no permitido. Solo se admite POST.' });
      respuesta.headers.set('Allow', 'POST, OPTIONS');
    } else if (tipo !== 'application/json') {
      respuesta = responderJson(415, { error: 'Se requiere application/json.' });
    } else {
      respuesta = await manejar(req);
    }
    const salida = new Headers(respuesta.headers);
    variarPorCors(salida);
    if (origen !== null) salida.set('Access-Control-Allow-Origin', origen);
    // El canje y el reporte pueden devolver credenciales o claves de seguimiento.
    salida.set('Cache-Control', 'no-store');
    return new Response(respuesta.body, {
      status: respuesta.status,
      statusText: respuesta.statusText,
      headers: salida,
    });
  };
}

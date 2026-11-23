// Edge Function de Supabase (Deno): canjea un código QR de un solo uso por una sesión del FDE.
// Variables inyectadas automáticamente por Supabase: SUPABASE_URL y SUPABASE_SERVICE_ROLE_KEY.
import { createClient } from 'https://esm.sh/@supabase/supabase-js@2';

import { protegerPost, responderJson as responder } from '../_shared/seguridad-http.ts';

const LIMITE_INTENTOS = 5;
const VENTANA_MS = 60_000;
const fallosPorIp = new Map<string, number[]>();

function ipCliente(req: Request): string {
  const fwd = req.headers.get('x-forwarded-for');
  if (fwd) return fwd.split(',')[0].trim();
  return req.headers.get('x-real-ip') ?? 'desconocida';
}

function estaLimitada(ip: string): boolean {
  const ahora = Date.now();
  const recientes = (fallosPorIp.get(ip) ?? []).filter((t) => ahora - t < VENTANA_MS);
  fallosPorIp.set(ip, recientes);
  return recientes.length >= LIMITE_INTENTOS;
}

function registrarFallo(ip: string) {
  const ahora = Date.now();
  const recientes = (fallosPorIp.get(ip) ?? []).filter((t) => ahora - t < VENTANA_MS);
  recientes.push(ahora);
  fallosPorIp.set(ip, recientes);
}

Deno.serve(protegerPost(Deno.env.get('CASTOR_ORIGENES_PERMITIDOS'), async (req) => {
  const ip = ipCliente(req);
  if (estaLimitada(ip)) {
    return responder(429, { error: 'Demasiados intentos fallidos. Espera un minuto y vuelve a intentar.' });
  }

  let codigo = '';
  let nombreDispositivo = 'Celular';
  try {
    const body = (await req.json()) as { codigo?: unknown; nombre?: unknown };
    if (typeof body.codigo === 'string') {
      codigo = body.codigo.replace(/[^A-Za-z0-9]/g, '').toUpperCase();
    }
    if (typeof body.nombre === 'string' && body.nombre.trim()) {
      nombreDispositivo = body.nombre.trim().slice(0, 60);
    }
  } catch {
    registrarFallo(ip);
    return responder(400, { error: 'Código inválido o vencido.' });
  }

  if (codigo.length < 6 || codigo.length > 12) {
    registrarFallo(ip);
    return responder(400, { error: 'Código inválido o vencido.' });
  }

  const url = Deno.env.get('SUPABASE_URL');
  const serviceKey = Deno.env.get('SUPABASE_SERVICE_ROLE_KEY');
  if (!url || !serviceKey) {
    return responder(500, { error: 'Falta configuración interna de Supabase.' });
  }

  const admin = createClient(url, serviceKey, {
    auth: { autoRefreshToken: false, persistSession: false },
  });

  // Marca el código como usado de forma atómica solo si no está usado y no ha vencido.
  const ahoraIso = new Date().toISOString();
  const { data: fila, error: errCodigo } = await admin
    .from('codigos_vinculacion')
    .update({ usado: true })
    .eq('codigo', codigo)
    .eq('usado', false)
    .gt('expira', ahoraIso)
    .select('usuario_id')
    .maybeSingle();

  if (errCodigo || !fila?.usuario_id) {
    registrarFallo(ip);
    return responder(400, { error: 'Código inválido o vencido.' });
  }

  // Comprueba que el dueño del código tenga rol 'fde' en public.perfiles.
  const { data: perfil, error: errPerfil } = await admin
    .from('perfiles')
    .select('rol')
    .eq('id', fila.usuario_id)
    .maybeSingle();

  if (errPerfil || perfil?.rol !== 'fde') {
    registrarFallo(ip);
    return responder(400, { error: 'Código inválido o vencido.' });
  }

  // Obtiene el correo del FDE y genera un magiclink para verificar con verifyOtp en el celular.
  const { data: userRes, error: errUser } = await admin.auth.admin.getUserById(fila.usuario_id);
  const email = userRes?.user?.email;
  if (errUser || !email) {
    return responder(400, { error: 'Código inválido o vencido.' });
  }

  const { data: linkData, error: errLink } = await admin.auth.admin.generateLink({
    type: 'magiclink',
    email,
  });

  const tokenHash = linkData?.properties?.hashed_token;
  if (errLink || !tokenHash) {
    return responder(500, { error: 'No se pudo generar la sesión móvil.' });
  }

  // Registra el dispositivo vinculado.
  await admin.from('dispositivos').insert({
    usuario_id: fila.usuario_id,
    nombre: nombreDispositivo,
  });

  return responder(200, { token_hash: tokenHash, email });
}));

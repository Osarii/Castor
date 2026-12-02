// Edge Function de Supabase (Deno): canjea un código QR de un solo uso por una sesión del FDE.
// Variables inyectadas automáticamente por Supabase: SUPABASE_URL y SUPABASE_SERVICE_ROLE_KEY.
import { createClient } from 'https://esm.sh/@supabase/supabase-js@2';

import { protegerPost, responderJson as responder } from '../_shared/seguridad-http.ts';

import { ipCliente, leerObjetoJson, limitarIntentos } from '../_shared/limites.ts';

const admitirIntento = limitarIntentos(5, 60_000);
const MAX_CUERPO_BYTES = 4096;

Deno.serve(protegerPost(Deno.env.get('CASTOR_ORIGENES_PERMITIDOS'), async (req) => {
  if (!admitirIntento(ipCliente(req))) {
    return responder(429, { error: 'Demasiados intentos. Espera un minuto y vuelve a intentar.' });
  }

  const entrada = await leerObjetoJson(req, MAX_CUERPO_BYTES);
  if ('estado' in entrada) {
    return responder(entrada.estado, {
      error: entrada.estado === 413 ? 'El cuerpo es demasiado grande.' : 'Código inválido o vencido.',
    });
  }
  const { codigo: valor, nombre } = entrada.datos;
  const codigo = typeof valor === 'string' ? valor.replace(/[^A-Za-z0-9]/g, '').toUpperCase() : '';
  const nombreDispositivo = (typeof nombre === 'string' ? nombre.trim().slice(0, 60) : '') || 'Celular';

  if (codigo.length < 6 || codigo.length > 12) {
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

  try {
    const { data, error } = await admin.rpc('verificar_y_registrar_limite_escucha', {
      p_origen: `canje:${ipCliente(req)}`,
      p_max_intentos: 5,
      p_ventana_seg: 60,
    });
    if (!error && data === false) return responder(429, { error: 'Demasiados intentos. Espera un minuto y vuelve a intentar.' });
    if (error || data !== true) return responder(503, { error: 'El canje no está disponible temporalmente.' });
  } catch {
    return responder(503, { error: 'El canje no está disponible temporalmente.' });
  }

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
    return responder(400, { error: 'Código inválido o vencido.' });
  }

  // Comprueba que el dueño del código tenga rol 'fde' en public.perfiles.
  const { data: perfil, error: errPerfil } = await admin
    .from('perfiles')
    .select('rol')
    .eq('id', fila.usuario_id)
    .maybeSingle();

  if (errPerfil || perfil?.rol !== 'fde') {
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

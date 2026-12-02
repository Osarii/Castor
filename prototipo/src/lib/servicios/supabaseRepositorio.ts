// Repositorio Supabase compartido entre escritorio y móvil.
import { supabase, supabaseConfigurado } from '$lib/supabase';
import { construirTituloSolicitud, validarNuevoTitulo } from '$lib/util/tituloSolicitud';
import type {
  AudioSubido,
  AvisoDb,
  DispositivoDb,
  EventoTrabajoDb,
  LanzamientoDb,
  PerfilDb,
  ServicioMovil,
  SesionAuth,
  TrabajoDb,
} from '../../movil/datos/tipos';

export function traducirErrorSupabase(err: { message?: string } | null | undefined, defecto: string): Error {
  const msg = (err?.message ?? '').toLowerCase();
  if (msg.includes('invalid login credentials')) {
    return new Error('Correo o contraseña incorrectos.');
  }
  if (msg.includes('email not confirmed')) {
    return new Error('Revisa tu correo y confirma tu cuenta antes de entrar.');
  }
  if (msg.includes('user already registered')) {
    return new Error('Ya existe una cuenta registrada con ese correo.');
  }
  if (msg.includes('password should be at least')) {
    return new Error('La contraseña debe tener al menos 6 caracteres.');
  }
  if (msg.includes('rate limit') || msg.includes('too many requests')) {
    return new Error('Demasiados intentos seguidos. Espera un momento y vuelve a intentar.');
  }
  if (msg.includes('row-level security')) {
    return new Error('No tienes permiso para realizar esta acción.');
  }
  return new Error(err?.message || defecto);
}

function cliente() {
  if (!supabase) throw new Error('Falta configurar Supabase en .env.local.');
  return supabase;
}

function limpiarNombreArchivo(nombre: string): string {
  return nombre.replace(/[^a-zA-Z0-9._-]/g, '_').slice(0, 80) || 'audio.webm';
}

async function adjuntarPerfilesEmpresarios(filas: TrabajoDb[]): Promise<TrabajoDb[]> {
  if (!supabase || filas.length === 0) return filas;
  const ids = [...new Set(filas.map((f) => f.empresario_id).filter(Boolean))];
  if (ids.length === 0) return filas;
  const { data } = await supabase
    .from('perfiles')
    .select('id, nombre, negocio')
    .in('id', ids);
  if (!data || data.length === 0) return filas;
  const porId = new Map<string, { nombre: string; negocio: string }>();
  for (const p of data as { id: string; nombre?: string | null; negocio?: string | null }[]) {
    porId.set(p.id, {
      nombre: p.nombre?.trim() ?? '',
      negocio: p.negocio?.trim() ?? '',
    });
  }
  return filas.map((f) => {
    const perfil = porId.get(f.empresario_id);
    if (!perfil) return f;
    return {
      ...f,
      empresario_nombre: perfil.nombre || null,
      empresario_negocio: perfil.negocio || null,
    };
  });
}

export async function guardarCodigoVinculacion(
  usuarioId: string,
  codigo: string,
  expiraIso: string
): Promise<void> {
  const db = cliente();
  const { error } = await db.from('codigos_vinculacion').insert({
    codigo,
    usuario_id: usuarioId,
    expira: expiraIso,
    usado: false,
  });
  if (error) throw traducirErrorSupabase(error, 'No se pudo generar el código QR.');
}

export async function consultarCodigoVinculacionUsado(codigo: string): Promise<boolean> {
  if (!supabase) return false;
  const { data } = await supabase
    .from('codigos_vinculacion')
    .select('usado')
    .eq('codigo', codigo)
    .maybeSingle();
  return Boolean(data?.usado);
}

export const repositorioSupabase: ServicioMovil = {
  get configurado() {
    return supabaseConfigurado;
  },

  async obtenerSesion(): Promise<SesionAuth | null> {
    if (!supabase) return null;
    const { data, error } = await supabase.auth.getSession();
    if (error) throw traducirErrorSupabase(error, 'No se pudo comprobar tu sesión.');
    const u = data.session?.user;
    if (!u) return null;
    return { userId: u.id, correo: u.email ?? '' };
  },

  escucharAuth(alCambiar) {
    if (!supabase) return () => {};
    const { data } = supabase.auth.onAuthStateChange((_evento, sesion) => {
      const u = sesion?.user;
      alCambiar(u ? { userId: u.id, correo: u.email ?? '' } : null);
    });
    return () => data.subscription.unsubscribe();
  },

  async iniciarSesion(correo, contrasena) {
    const db = cliente();
    const { data, error } = await db.auth.signInWithPassword({
      email: correo.trim(),
      password: contrasena,
    });
    if (error || !data.user) throw traducirErrorSupabase(error, 'No se pudo iniciar sesión.');
    return { userId: data.user.id, correo: data.user.email ?? correo.trim() };
  },

  async canjearCodigoQr(codigo, nombre) {
    const db = cliente();
    const { data, error } = await db.functions.invoke<{
      token_hash?: string;
      email?: string;
      error?: string;
    }>('canjear-codigo', {
      body: { codigo, nombre: nombre?.trim() || 'Celular' },
    });

    if (error || !data?.token_hash) {
      throw new Error(data?.error || 'Código inválido o vencido.');
    }

    const { data: otpData, error: otpErr } = await db.auth.verifyOtp({
      token_hash: data.token_hash,
      type: 'magiclink',
    });
    if (otpErr || !otpData.user) {
      throw traducirErrorSupabase(otpErr, 'No se pudo completar el acceso con el código.');
    }
    return { userId: otpData.user.id, correo: otpData.user.email ?? data.email ?? '' };
  },

  async registrarEmpresario(correo, contrasena, nombre, negocio) {
    const db = cliente();
    const { data, error } = await db.auth.signUp({
      email: correo.trim(),
      password: contrasena,
      options: {
        data: {
          nombre: nombre.trim(),
          negocio: negocio.trim(),
        },
      },
    });
    if (error) throw traducirErrorSupabase(error, 'No se pudo crear la cuenta.');
    const u = data.session?.user;
    return {
      sesion: u ? { userId: u.id, correo: u.email ?? correo.trim() } : null,
      requiereConfirmacion: !data.session,
    };
  },

  async recuperarContrasena(correo) {
    const db = cliente();
    const { error } = await db.auth.resetPasswordForEmail(correo.trim());
    if (error) throw traducirErrorSupabase(error, 'No se pudo enviar el correo de recuperación.');
  },

  async cerrarSesion() {
    if (!supabase) return;
    const { error } = await supabase.auth.signOut();
    if (error) throw traducirErrorSupabase(error, 'No se pudo cerrar la sesión.');
  },

  async obtenerPerfil(userId) {
    const db = cliente();
    const { data, error } = await db
      .from('perfiles')
      .select('id, rol, nombre, negocio, creado')
      .eq('id', userId)
      .maybeSingle();
    if (error) throw traducirErrorSupabase(error, 'No se pudo cargar tu perfil.');
    return (data as PerfilDb | null) ?? null;
  },

  async listarTrabajos(paginacion) {
    const db = cliente();
    const limite = Math.max(1, Math.min(200, paginacion?.limite ?? 100));
    const desde = Math.max(0, paginacion?.desde ?? 0);
    const base = db
      .from('trabajos')
      .select('id, empresario_id, fde_id, titulo, resumen, estado, reparaciones, creado, actualizado')
      .order('actualizado', { ascending: false });
    const { data, error } = await (desde > 0 ? base.range(desde, desde + limite - 1) : base.limit(limite));
    if (error) throw traducirErrorSupabase(error, 'No se pudieron cargar los trabajos.');
    return adjuntarPerfilesEmpresarios((data as TrabajoDb[]) ?? []);
  },

  async crearTrabajoEmpresario(userId, titulo, resumen) {
    const db = cliente();
    const tituloFinal = titulo.trim() || construirTituloSolicitud(null);
    const { data, error } = await db
      .from('trabajos')
      .insert({
        empresario_id: userId,
        titulo: tituloFinal,
        resumen: resumen.trim(),
        estado: 'recibido',
      })
      .select('id, empresario_id, fde_id, titulo, resumen, estado, reparaciones, creado, actualizado')
      .single();
    if (error || !data) throw traducirErrorSupabase(error, 'No se pudo enviar tu problema.');
    const trabajo = data as TrabajoDb;
    await db.from('eventos_trabajo').insert({
      trabajo_id: trabajo.id,
      tipo: 'recibido',
      texto: `Problema enviado por el empresario: ${resumen.trim().slice(0, 180)}`,
    });
    return trabajo;
  },

  async crearTrabajoFde(userId, clienteNombre, titulo) {
    const db = cliente();
    const nombreFinal = titulo?.trim()
      ? `${clienteNombre.trim()} · ${titulo.trim()}`
      : `Trabajo para ${clienteNombre.trim()}`;
    const { data, error } = await db
      .from('trabajos')
      .insert({
        empresario_id: userId,
        fde_id: userId,
        titulo: nombreFinal,
        resumen: `Creado por el consultor para ${clienteNombre.trim()}.`,
        estado: 'revision',
      })
      .select('id, empresario_id, fde_id, titulo, resumen, estado, reparaciones, creado, actualizado')
      .single();
    if (error || !data) throw traducirErrorSupabase(error, 'No se pudo crear el trabajo.');
    const trabajo = data as TrabajoDb;
    await db.from('eventos_trabajo').insert({
      trabajo_id: trabajo.id,
      tipo: 'creado_fde',
      texto: `Trabajo creado para ${clienteNombre.trim()}.`,
    });
    return trabajo;
  },

  async aceptarTrabajoFde(trabajoId, fdeId) {
    const db = cliente();
    const { data, error } = await db
      .from('trabajos')
      .update({
        fde_id: fdeId,
        estado: 'revision',
        actualizado: new Date().toISOString(),
      })
      .eq('id', trabajoId)
      .select('id, empresario_id, fde_id, titulo, resumen, estado, reparaciones, creado, actualizado')
      .single();
    if (error || !data) throw traducirErrorSupabase(error, 'No se pudo aceptar el trabajo.');
    await db.from('eventos_trabajo').insert({
      trabajo_id: trabajoId,
      tipo: 'tomado_por_fde',
      texto: 'El consultor FDE tomó este trabajo y empezó la revisión.',
    });
    const [conPerfil] = await adjuntarPerfilesEmpresarios([data as TrabajoDb]);
    return conPerfil;
  },

  async renombrarTrabajo(trabajoId, titulo) {
    const validacion = validarNuevoTitulo(titulo);
    if (!validacion.ok) throw new Error(validacion.error);
    const db = cliente();
    const { data, error } = await db
      .from('trabajos')
      .update({ titulo: validacion.titulo })
      .eq('id', trabajoId)
      .select('id, empresario_id, fde_id, titulo, resumen, estado, reparaciones, creado, actualizado')
      .single();
    if (error || !data) {
      throw traducirErrorSupabase(error, 'No se pudo renombrar el trabajo.');
    }
    const [conPerfil] = await adjuntarPerfilesEmpresarios([data as TrabajoDb]);
    return conPerfil;
  },

  async aceptarPropuestaEmpresario(trabajoId) {
    const db = cliente();
    const { data, error } = await db
      .from('trabajos')
      .update({
        estado: 'aceptado',
        actualizado: new Date().toISOString(),
      })
      .eq('id', trabajoId)
      .select('id, empresario_id, fde_id, titulo, resumen, estado, reparaciones, creado, actualizado')
      .single();
    if (error || !data) throw traducirErrorSupabase(error, 'No se pudo aceptar la propuesta.');
    await db.from('eventos_trabajo').insert({
      trabajo_id: trabajoId,
      tipo: 'propuesta_aceptada',
      texto: 'El empresario aceptó la propuesta.',
    });
    return data as TrabajoDb;
  },

  async listarEventos(trabajoId, paginacion) {
    const db = cliente();
    const limite = Math.max(1, Math.min(500, paginacion?.limite ?? 200));
    const desde = Math.max(0, paginacion?.desde ?? 0);
    const base = db
      .from('eventos_trabajo')
      .select('id, trabajo_id, tipo, texto, creado')
      .eq('trabajo_id', trabajoId)
      .order('creado', { ascending: true });
    const { data, error } = await (desde > 0 ? base.range(desde, desde + limite - 1) : base.limit(limite));
    if (error) throw traducirErrorSupabase(error, 'No se pudo cargar la línea de tiempo.');
    return (data as EventoTrabajoDb[]) ?? [];
  },

  async crearEvento(trabajoId, tipo, texto) {
    const db = cliente();
    const { data, error } = await db
      .from('eventos_trabajo')
      .insert({ trabajo_id: trabajoId, tipo, texto: texto.trim() })
      .select('id, trabajo_id, tipo, texto, creado')
      .single();
    if (error || !data) throw traducirErrorSupabase(error, 'No se pudo guardar la instrucción.');
    return data as EventoTrabajoDb;
  },

  async subirAudio(userId, archivo, nombre): Promise<AudioSubido> {
    const db = cliente();
    const limpio = limpiarNombreArchivo(nombre);
    const ruta = `${userId}/${Date.now()}-${limpio}`;
    const { error } = await db.storage.from('audios').upload(ruta, archivo, { upsert: false });
    if (error) throw traducirErrorSupabase(error, 'No se pudo subir el audio.');
    return { ruta, nombre: limpio };
  },

  async borrarAudio(ruta) {
    const db = cliente();
    const { error } = await db.storage.from('audios').remove([ruta]);
    if (error) throw traducirErrorSupabase(error, 'No se pudo borrar el audio.');
  },

  async listarAvisos(userId, paginacion) {
    const db = cliente();
    const limite = Math.max(1, Math.min(200, paginacion?.limite ?? 100));
    const desde = Math.max(0, paginacion?.desde ?? 0);
    const base = db
      .from('avisos')
      .select('id, destinatario_id, trabajo_id, tipo, titulo, detalle, resuelto, creado')
      .eq('destinatario_id', userId)
      .order('creado', { ascending: false });
    const { data, error } = await (desde > 0 ? base.range(desde, desde + limite - 1) : base.limit(limite));
    if (error) throw traducirErrorSupabase(error, 'No se pudieron cargar los avisos.');
    return (data as AvisoDb[]) ?? [];
  },

  async resolverAviso(avisoId) {
    const db = cliente();
    const { data, error } = await db
      .from('avisos')
      .update({ resuelto: true })
      .eq('id', avisoId)
      .select('id, destinatario_id, trabajo_id, tipo, titulo, detalle, resuelto, creado')
      .single();
    if (error || !data) throw traducirErrorSupabase(error, 'No se pudo resolver el aviso.');
    return data as AvisoDb;
  },

  suscribirAvisos(userId, alLlegar, alEstado) {
    if (!supabase) return () => {};
    const canal = supabase
      .channel(`avisos-${userId}`)
      .on(
        'postgres_changes',
        {
          event: 'INSERT',
          schema: 'public',
          table: 'avisos',
          filter: `destinatario_id=eq.${userId}`,
        },
        (payload) => {
          if (payload.new) alLlegar(payload.new as AvisoDb);
        }
      )
      .subscribe((status) => {
        if (!alEstado) return;
        if (status === 'SUBSCRIBED') alEstado(true);
        else if (status === 'CHANNEL_ERROR' || status === 'TIMED_OUT' || status === 'CLOSED') {
          alEstado(false);
        }
      });
    return () => {
      supabase?.removeChannel(canal);
    };
  },

  async listarDispositivos(userId) {
    const db = cliente();
    const { data, error } = await db
      .from('dispositivos')
      .select('id, usuario_id, nombre, vinculado')
      .eq('usuario_id', userId)
      .order('vinculado', { ascending: false });
    if (error) throw traducirErrorSupabase(error, 'No se pudieron cargar los dispositivos.');
    return (data as DispositivoDb[]) ?? [];
  },

  async desvincularDispositivo(id) {
    const db = cliente();
    const { error } = await db.from('dispositivos').delete().eq('id', id);
    if (error) throw traducirErrorSupabase(error, 'No se pudo desvincular el dispositivo.');
  },

  async crearLanzamiento(trabajoId, fdeId, objetivo, origen) {
    const db = cliente();
    const objLimpio = objetivo.trim();
    if (objLimpio.length < 1 || objLimpio.length > 1200) {
      throw new Error('El objetivo debe tener entre 1 y 1200 caracteres.');
    }
    const { data, error } = await db
      .from('lanzamientos')
      .insert({
        trabajo_id: trabajoId,
        fde_id: fdeId,
        objetivo: objLimpio,
        origen,
        estado: 'pendiente',
      })
      .select('id, trabajo_id, fde_id, origen, objetivo, estado, run_id, resultado, error, creado, actualizado')
      .single();
    if (error || !data) throw traducirErrorSupabase(error, 'No se pudo crear el lanzamiento.');
    return data as LanzamientoDb;
  },

  async obtenerUltimoLanzamiento(trabajoId) {
    const db = cliente();
    const { data, error } = await db
      .from('lanzamientos')
      .select('id, trabajo_id, fde_id, origen, objetivo, estado, run_id, resultado, error, creado, actualizado')
      .eq('trabajo_id', trabajoId)
      .order('creado', { ascending: false })
      .limit(1)
      .maybeSingle();
    if (error) throw traducirErrorSupabase(error, 'No se pudo consultar el último lanzamiento.');
    return (data as LanzamientoDb | null) ?? null;
  },
};

// Estado de sesión real del FDE en escritorio y vinculación QR real con Supabase.
import { supabase, supabaseConfigurado } from '$lib/supabase';
import { construirCargaQr, generarCodigoSeguro, VIGENCIA_QR_MS } from '$lib/util/codigoQr';

export type DispositivoReal = {
  id: string;
  nombre: string;
  vinculado: string;
};

export type UsuarioFdeEscritorio = {
  id: string;
  correo: string;
  nombre: string;
};

export interface ServicioAuthEscritorio {
  readonly configurado: boolean;
  readonly urlMovil: string;
  obtenerSesionFde(): Promise<UsuarioFdeEscritorio | null>;
  iniciarSesionFde(correo: string, contrasena: string): Promise<UsuarioFdeEscritorio>;
  cerrarSesion(): Promise<void>;
  guardarCodigo(usuarioId: string, codigo: string, expiraIso: string): Promise<void>;
  consultarCodigoUsado(codigo: string): Promise<boolean>;
  listarDispositivos(usuarioId: string): Promise<DispositivoReal[]>;
  eliminarDispositivo(id: string): Promise<void>;
}

const servicioSupabaseEscritorio: ServicioAuthEscritorio = {
  get configurado() {
    return supabaseConfigurado;
  },
  get urlMovil() {
    return (import.meta.env.VITE_URL_MOVIL ?? '').trim();
  },

  async obtenerSesionFde() {
    if (!supabase) return null;
    const { data, error } = await supabase.auth.getSession();
    if (error || !data.session?.user) return null;
    const u = data.session.user;
    const { data: perfil } = await supabase
      .from('perfiles')
      .select('rol, nombre')
      .eq('id', u.id)
      .maybeSingle();
    if (perfil?.rol !== 'fde') return null;
    return { id: u.id, correo: u.email ?? '', nombre: perfil.nombre || 'Consultor FDE' };
  },

  async iniciarSesionFde(correo, contrasena) {
    if (!supabase) throw new Error('Falta configurar Supabase en .env.local.');
    const { data, error } = await supabase.auth.signInWithPassword({
      email: correo.trim(),
      password: contrasena,
    });
    if (error || !data.user) {
      // Un fallo de red o de política de seguridad no es una contraseña mala: se dice tal cual.
      const sinRespuesta = Boolean(error) && (error?.name === 'AuthRetryableFetchError' || !error?.status);
      // Supabase responde 401 «Invalid API key» cuando la clave anon compilada en la app no es válida.
      const claveInvalida = error?.status === 401 || /api key/i.test(error?.message ?? '');
      throw new Error(
        claveInvalida
          ? 'La clave de Supabase de esta versión de Quimera no es válida. No es tu contraseña: avisa a quien publicó la app.'
          : sinRespuesta
            ? `No se pudo conectar con Supabase (${error?.message ?? 'sin respuesta'}). Revisa la conexión.`
            : 'Correo o contraseña incorrectos.',
      );
    }
    const { data: perfil, error: errPerfil } = await supabase
      .from('perfiles')
      .select('rol, nombre')
      .eq('id', data.user.id)
      .maybeSingle();
    if (errPerfil || perfil?.rol !== 'fde') {
      await supabase.auth.signOut();
      throw new Error('Esta cuenta no tiene rol de consultor FDE.');
    }
    return {
      id: data.user.id,
      correo: data.user.email ?? correo.trim(),
      nombre: perfil.nombre || 'Consultor FDE',
    };
  },

  async cerrarSesion() {
    if (!supabase) return;
    await supabase.auth.signOut();
  },

  async guardarCodigo(usuarioId, codigo, expiraIso) {
    if (!supabase) throw new Error('Falta configurar Supabase.');
    const { error } = await supabase.from('codigos_vinculacion').insert({
      codigo,
      usuario_id: usuarioId,
      expira: expiraIso,
      usado: false,
    });
    if (error) throw new Error('No se pudo generar el código QR en Supabase.');
  },

  async consultarCodigoUsado(codigo) {
    if (!supabase) return false;
    const { data } = await supabase
      .from('codigos_vinculacion')
      .select('usado')
      .eq('codigo', codigo)
      .maybeSingle();
    return Boolean(data?.usado);
  },

  async listarDispositivos(usuarioId) {
    if (!supabase) return [];
    const { data, error } = await supabase
      .from('dispositivos')
      .select('id, nombre, vinculado')
      .eq('usuario_id', usuarioId)
      .order('vinculado', { ascending: false });
    if (error) throw new Error('No se pudieron cargar los dispositivos vinculados.');
    return (data as DispositivoReal[]) ?? [];
  },

  async eliminarDispositivo(id) {
    if (!supabase) return;
    const { error } = await supabase.from('dispositivos').delete().eq('id', id);
    if (error) throw new Error('No se pudo desvincular el dispositivo.');
  },
};

let servicioActual: ServicioAuthEscritorio = servicioSupabaseEscritorio;

export function configurarServicioAuthEscritorio(s: ServicioAuthEscritorio) {
  servicioActual = s;
}

export function restablecerServicioAuthEscritorio() {
  servicioActual = servicioSupabaseEscritorio;
}

export const authFde = $state({
  configurado: true,
  cargando: false,
  usuario: null as UsuarioFdeEscritorio | null,
  codigoActivo: null as { codigo: string; cargaQr: string; expiraMs: number } | null,
  segundosRestantes: 0,
  recienVinculado: false,
  dispositivosReales: [] as DispositivoReal[],
  error: null as string | null,
});

export async function iniciarAuthEscritorio() {
  authFde.configurado = servicioActual.configurado;
  authFde.error = null;
  if (!servicioActual.configurado) return;
  authFde.cargando = true;
  try {
    const u = await servicioActual.obtenerSesionFde();
    authFde.usuario = u;
    if (u) {
      authFde.dispositivosReales = await servicioActual.listarDispositivos(u.id);
    }
  } catch (err) {
    authFde.error = err instanceof Error ? err.message : String(err);
  } finally {
    authFde.cargando = false;
  }
}

export async function entrarFdeEscritorio(correo: string, contrasena: string): Promise<boolean> {
  authFde.error = null;
  if (!correo.trim() || !correo.includes('@')) {
    authFde.error = 'Escribe un correo electrónico válido.';
    return false;
  }
  if (contrasena.length < 6) {
    authFde.error = 'Escribe tu contraseña (mínimo 6 caracteres).';
    return false;
  }
  try {
    const u = await servicioActual.iniciarSesionFde(correo, contrasena);
    authFde.usuario = u;
    authFde.dispositivosReales = await servicioActual.listarDispositivos(u.id);
    return true;
  } catch (err) {
    authFde.error = err instanceof Error ? err.message : String(err);
    return false;
  }
}

export async function cerrarSesionEscritorio() {
  authFde.error = null;
  await servicioActual.cerrarSesion();
  authFde.usuario = null;
  authFde.codigoActivo = null;
  authFde.segundosRestantes = 0;
  authFde.recienVinculado = false;
  authFde.dispositivosReales = [];
}

export async function generarCodigoQrReal(): Promise<string | null> {
  if (!authFde.usuario) return null;
  authFde.error = null;
  authFde.recienVinculado = false;
  const codigo = generarCodigoSeguro();
  const expiraMs = Date.now() + VIGENCIA_QR_MS;
  try {
    await servicioActual.guardarCodigo(authFde.usuario.id, codigo, new Date(expiraMs).toISOString());
    authFde.codigoActivo = {
      codigo,
      cargaQr: construirCargaQr(codigo, servicioActual.urlMovil),
      expiraMs,
    };
    authFde.segundosRestantes = Math.ceil(VIGENCIA_QR_MS / 1000);
    return codigo;
  } catch (err) {
    authFde.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export function actualizarCuentaRegresivaQr() {
  if (!authFde.codigoActivo) {
    authFde.segundosRestantes = 0;
    return;
  }
  const rest = Math.max(0, Math.ceil((authFde.codigoActivo.expiraMs - Date.now()) / 1000));
  authFde.segundosRestantes = rest;
}

export async function verificarCanjeCodigo(): Promise<boolean> {
  if (!authFde.usuario || !authFde.codigoActivo) return false;
  const usado = await servicioActual.consultarCodigoUsado(authFde.codigoActivo.codigo);
  if (usado) {
    authFde.recienVinculado = true;
    authFde.codigoActivo = null;
    authFde.segundosRestantes = 0;
    authFde.dispositivosReales = await servicioActual.listarDispositivos(authFde.usuario.id);
    return true;
  }
  return false;
}

export async function desvincularDispositivoReal(id: string): Promise<boolean> {
  authFde.error = null;
  try {
    await servicioActual.eliminarDispositivo(id);
    authFde.dispositivosReales = authFde.dispositivosReales.filter((d) => d.id !== id);
    return true;
  } catch (err) {
    authFde.error = err instanceof Error ? err.message : String(err);
    return false;
  }
}

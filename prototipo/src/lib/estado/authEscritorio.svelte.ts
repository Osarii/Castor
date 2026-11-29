// Estado de sesión real del FDE en escritorio y vinculación QR real con Supabase.
import { iniciarGithub } from '$lib/servicios/githubEscritorio';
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
  esFde: boolean;
};

export interface ServicioAuthEscritorio {
  readonly configurado: boolean;
  readonly urlMovil: string;
  obtenerSesionFde(): Promise<UsuarioFdeEscritorio | null>;
  iniciarSesionGithub(signal: AbortSignal, alIntercambiar: () => void): Promise<void>;
  actualizarCorreo(correo: string): Promise<string>;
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
    return { id: u.id, correo: u.email ?? '', nombre: perfil?.nombre || 'Usuario de Quimera', esFde: perfil?.rol === 'fde' };
  },

  iniciarSesionGithub: iniciarGithub,

  async actualizarCorreo(correo) {
    if (!supabase) throw new Error('Falta configurar Supabase.');
    const { data, error } = await supabase.auth.updateUser({ email: correo });
    if (error) throw new Error('No se pudo solicitar el cambio de correo. Revisa la dirección, la conexión o intenta más tarde.');
    return data.user.email ?? '';
  },

  async cerrarSesion() {
    if (!supabase) return;
    const { error } = await supabase.auth.signOut();
    if (error) throw new Error('No se pudo cerrar la sesión. Reintenta.');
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
  esperandoGithub: false,
  completandoGithub: false,
  guardandoCorreo: false,
  mensajeCorreo: null as string | null,
  errorCorreo: null as string | null,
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
    if (u?.esFde) {
      authFde.dispositivosReales = await servicioActual.listarDispositivos(u.id);
    }
  } catch (err) {
    authFde.error = err instanceof Error ? err.message : String(err);
  } finally {
    authFde.cargando = false;
  }
}

let intentoGithub: AbortController | null = null;

export async function entrarConGithub(): Promise<boolean> {
  if (intentoGithub) return false;
  const intento = new AbortController();
  intentoGithub = intento;
  authFde.error = null;
  authFde.esperandoGithub = true;
  try {
    await servicioActual.iniciarSesionGithub(intento.signal, () => { authFde.completandoGithub = true; });
    if (intento.signal.aborted) return false;
    const usuario = await servicioActual.obtenerSesionFde();
    if (!usuario) throw new Error('No se recibió una sesión. Inicia un nuevo intento.');
    authFde.usuario = usuario;
    if (usuario.esFde) {
      // Un fallo de dispositivos no invalida una sesión correcta.
      try { authFde.dispositivosReales = await servicioActual.listarDispositivos(usuario.id); }
      catch { authFde.error = 'Entraste, pero no se pudieron cargar los dispositivos. Reintenta desde Vincular.'; }
    } else authFde.dispositivosReales = [];
    return true;
  } catch (err) {
    if (!intento.signal.aborted) authFde.error = err instanceof Error ? err.message : String(err);
    return false;
  } finally {
    intentoGithub = null;
    authFde.esperandoGithub = false;
    authFde.completandoGithub = false;
  }
}

export function cancelarAccesoGithub() {
  if (!authFde.completandoGithub) intentoGithub?.abort();
}

export async function cambiarCorreoEscritorio(correo: string): Promise<boolean> {
  if (authFde.guardandoCorreo) return false;
  authFde.errorCorreo = null;
  authFde.mensajeCorreo = null;
  const email = correo.trim();
  if (!authFde.usuario || !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
    authFde.errorCorreo = 'Escribe un correo electrónico válido.';
    return false;
  }
  if (email === authFde.usuario.correo) {
    authFde.errorCorreo = 'Ese ya es tu correo actual.';
    return false;
  }
  authFde.guardandoCorreo = true;
  try {
    const usuario = authFde.usuario;
    const actual = await servicioActual.actualizarCorreo(email);
    if (authFde.usuario === usuario) authFde.usuario.correo = actual;
    authFde.mensajeCorreo = 'Revisa tu correo para confirmar el cambio. Según la configuración, también debes confirmarlo en la dirección anterior.';
    return true;
  } catch (err) {
    authFde.errorCorreo = err instanceof Error ? err.message : 'No se pudo solicitar el cambio de correo.';
    return false;
  } finally { authFde.guardandoCorreo = false; }
}

export const AVISO_CONSULTOR = 'Esta sección usa datos de clientes en la nube. Un administrador debe habilitarte como consultor para acceder a Trabajos, teléfono, vinculación QR y avisos.';

export function esConsultor(): boolean { return authFde.usuario?.esFde === true; }

export async function cerrarSesionEscritorio() {
  authFde.error = null;
  try { await servicioActual.cerrarSesion(); }
  catch { authFde.error = 'No se pudo cerrar la sesión. Reintenta.'; return; }
  authFde.usuario = null;
  authFde.mensajeCorreo = null;
  authFde.errorCorreo = null;
  authFde.codigoActivo = null;
  authFde.segundosRestantes = 0;
  authFde.recienVinculado = false;
  authFde.dispositivosReales = [];
}

export async function generarCodigoQrReal(): Promise<string | null> {
  if (!esConsultor() || !authFde.usuario) { authFde.error = AVISO_CONSULTOR; return null; }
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
  if (!esConsultor() || !authFde.usuario || !authFde.codigoActivo) return false;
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
  if (!esConsultor()) { authFde.error = AVISO_CONSULTOR; return false; }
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

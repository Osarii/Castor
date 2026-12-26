// Estado de sesión real del FDE en escritorio y vinculación QR real con Supabase.
import { datosCorreo, errorCorreo, urlConfirmacionCorreo, type DatosCorreo } from './correo';
import { iniciarGithub } from '$lib/servicios/githubEscritorio';
import { presenciaMovil } from '$lib/servicios/presenciaMovil';
import {
  consultarCodigoVinculacionUsado,
  guardarCodigoVinculacion,
  repositorioSupabase,
} from '$lib/servicios/supabaseRepositorio';
import { supabase, supabaseConfigurado } from '$lib/supabase';
import { construirCargaQr, generarCodigoSeguro, VIGENCIA_QR_MS } from '$lib/util/codigoQr';

export type DispositivoReal = {
  id: string;
  nombre: string;
  vinculado: string;
};

export type UsuarioFdeEscritorio = DatosCorreo & {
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
  actualizarCorreo(correo: string): Promise<DatosCorreo>;
  obtenerCorreo(): Promise<{ id: string } & DatosCorreo>;
  reenviarCorreo(correo: string): Promise<void>;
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
    let perfil = null;
    try { perfil = await repositorioSupabase.obtenerPerfil(u.id); } catch { perfil = null; }
    return { id: u.id, ...datosCorreo(u), nombre: perfil?.nombre || 'Usuario de Quimera', esFde: perfil?.rol === 'fde' };
  },

  iniciarSesionGithub: iniciarGithub,

  async actualizarCorreo(correo) {
    if (!supabase) throw new Error('Falta configurar Supabase.');
    const emailRedirectTo = urlConfirmacionCorreo(import.meta.env.VITE_URL_CONFIRMACION_CORREO ?? '');
    const { data, error } = await supabase.auth.updateUser({ email: correo }, emailRedirectTo ? { emailRedirectTo } : undefined);
    if (error) throw new Error(errorCorreo(error));
    return datosCorreo(data.user);
  },

  async obtenerCorreo() {
    if (!supabase) throw new Error('Falta configurar Supabase.');
    const { data, error } = await supabase.auth.getUser();
    if (error || !data.user) throw new Error('No se pudo actualizar el correo. Revisa la conexión e intenta de nuevo.');
    return { id: data.user.id, ...datosCorreo(data.user) };
  },

  async reenviarCorreo(correo) {
    if (!supabase) throw new Error('Falta configurar Supabase.');
    const emailRedirectTo = urlConfirmacionCorreo(import.meta.env.VITE_URL_CONFIRMACION_CORREO ?? '');
    const { error } = await supabase.auth.resend({ type: 'email_change', email: correo, options: emailRedirectTo ? { emailRedirectTo } : undefined });
    if (error) throw new Error(errorCorreo(error));
  },

  async cerrarSesion() {
    await repositorioSupabase.cerrarSesion();
  },

  async guardarCodigo(usuarioId, codigo, expiraIso) {
    await guardarCodigoVinculacion(usuarioId, codigo, expiraIso);
  },

  async consultarCodigoUsado(codigo) {
    return consultarCodigoVinculacionUsado(codigo);
  },

  async listarDispositivos(usuarioId) {
    if (!supabase) return [];
    const lista = await repositorioSupabase.listarDispositivos(usuarioId);
    return lista.map(({ id, nombre, vinculado }) => ({ id, nombre, vinculado }));
  },

  async eliminarDispositivo(id) {
    if (!supabase) return;
    await repositorioSupabase.desvincularDispositivo(id);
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
  cerrandoSesion: false,
  esperandoGithub: false,
  completandoGithub: false,
  guardandoCorreo: false,
  actualizandoCorreo: false,
  mensajeCorreo: null as string | null,
  errorCorreo: null as string | null,
  usuario: null as UsuarioFdeEscritorio | null,
  codigoActivo: null as { codigo: string; cargaQr: string; expiraMs: number } | null,
  segundosRestantes: 0,
  recienVinculado: false,
  dispositivosReales: [] as DispositivoReal[],
  error: null as string | null,
});

let revisionAuth = 0;

export function invalidarSesionEscritorio() {
  revisionAuth++;
  intentoGithub?.abort();
  authFde.usuario = null;
  authFde.cargando = false;
  authFde.mensajeCorreo = null;
  authFde.errorCorreo = null;
  authFde.codigoActivo = null;
  authFde.segundosRestantes = 0;
  authFde.recienVinculado = false;
  authFde.dispositivosReales = [];
  void presenciaMovil.sincronizar(null);
}

export async function iniciarAuthEscritorio() {
  const revision = ++revisionAuth;
  if (typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__ &&
      typeof window !== 'undefined' && window.__QUIMERA_USUARIO_PRUEBA__) {
    authFde.configurado = true;
    authFde.error = null;
    authFde.cargando = false;
    authFde.usuario = window.__QUIMERA_USUARIO_PRUEBA__;
    return;
  }
  authFde.configurado = servicioActual.configurado;
  authFde.error = null;
  if (!servicioActual.configurado) return;
  authFde.cargando = true;
  try {
    const u = await servicioActual.obtenerSesionFde();
    if (revision !== revisionAuth) return;
    authFde.usuario = u;
    void presenciaMovil.sincronizar(u?.id ?? null);
    authFde.dispositivosReales = [];
    if (u?.esFde) {
      const dispositivos = await servicioActual.listarDispositivos(u.id);
      if (revision === revisionAuth) authFde.dispositivosReales = dispositivos;
    }
  } catch (err) {
    if (revision === revisionAuth) authFde.error = err instanceof Error ? err.message : String(err);
  } finally {
    if (revision === revisionAuth) authFde.cargando = false;
  }
}

let intentoGithub: AbortController | null = null;

export async function entrarConGithub(): Promise<boolean> {
  if (intentoGithub) return false;
  const revision = ++revisionAuth;
  const intento = new AbortController();
  intentoGithub = intento;
  authFde.error = null;
  authFde.esperandoGithub = true;
  try {
    await servicioActual.iniciarSesionGithub(intento.signal, () => { authFde.completandoGithub = true; });
    if (intento.signal.aborted || revision !== revisionAuth) return false;
    const usuario = await servicioActual.obtenerSesionFde();
    if (revision !== revisionAuth) return false;
    if (!usuario) throw new Error('No se recibió una sesión. Inicia un nuevo intento.');
    authFde.usuario = usuario;
    void presenciaMovil.sincronizar(usuario.id);
    if (usuario.esFde) {
      // Un fallo de dispositivos no invalida una sesión correcta.
      try {
        const dispositivos = await servicioActual.listarDispositivos(usuario.id);
        if (revision !== revisionAuth) return false;
        authFde.dispositivosReales = dispositivos;
      }
      catch { if (revision === revisionAuth) authFde.error = 'Entraste, pero no se pudieron cargar los dispositivos. Reintenta desde Vincular.'; }
    } else authFde.dispositivosReales = [];
    return revision === revisionAuth;
  } catch (err) {
    if (!intento.signal.aborted && revision === revisionAuth) authFde.error = err instanceof Error ? err.message : String(err);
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
  if (authFde.guardandoCorreo || authFde.actualizandoCorreo) return false;
  authFde.errorCorreo = null;
  authFde.mensajeCorreo = null;
  const email = correo.trim();
  if (!authFde.usuario || !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
    authFde.errorCorreo = 'Escribe un correo electrónico válido.';
    return false;
  }
  if (email.toLowerCase() === authFde.usuario.correo.toLowerCase()) {
    authFde.errorCorreo = 'Ese ya es tu correo actual.';
    return false;
  }
  if (email.toLowerCase() === authFde.usuario.correoPendiente?.toLowerCase()) {
    authFde.errorCorreo = 'Ese cambio ya está pendiente. Usa Reenviar confirmación.';
    return false;
  }
  authFde.guardandoCorreo = true;
  const usuario = authFde.usuario;
  try {
    const actual = await servicioActual.actualizarCorreo(email);
    if (authFde.usuario !== usuario) return false;
    Object.assign(usuario, actual);
    authFde.mensajeCorreo = actual.correoPendiente
      ? 'Revisa tu correo para confirmar el cambio. Según la configuración, también debes confirmarlo en la dirección anterior.'
      : 'Correo actualizado. No hay una confirmación pendiente.';
    return true;
  } catch (err) {
    if (authFde.usuario === usuario) authFde.errorCorreo = err instanceof Error ? err.message : 'No se pudo solicitar el cambio de correo.';
    return false;
  } finally { authFde.guardandoCorreo = false; }
}

export async function actualizarCorreoEscritorio(): Promise<boolean> {
  const usuario = authFde.usuario;
  if (!usuario || authFde.actualizandoCorreo || authFde.guardandoCorreo) return false;
  authFde.actualizandoCorreo = true;
  authFde.errorCorreo = null;
  authFde.mensajeCorreo = null;
  try {
    const actual = await servicioActual.obtenerCorreo();
    if (authFde.usuario !== usuario || actual.id !== usuario.id) return false;
    Object.assign(usuario, actual);
    authFde.mensajeCorreo = actual.correoPendiente
      ? 'Todavía falta confirmar el cambio. Revisa ambas bandejas de correo.'
      : 'Estado del correo actualizado.';
    return true;
  } catch (err) {
    if (authFde.usuario === usuario) authFde.errorCorreo = err instanceof Error ? err.message : 'No se pudo actualizar el correo.';
    return false;
  } finally { authFde.actualizandoCorreo = false; }
}

export async function reenviarCorreoEscritorio(): Promise<boolean> {
  const usuario = authFde.usuario;
  if (!usuario?.correoPendiente || authFde.guardandoCorreo || authFde.actualizandoCorreo) return false;
  authFde.guardandoCorreo = true;
  authFde.errorCorreo = null;
  authFde.mensajeCorreo = null;
  try {
    await servicioActual.reenviarCorreo(usuario.correoPendiente);
    if (authFde.usuario !== usuario) return false;
    authFde.mensajeCorreo = 'Confirmación reenviada. Revisa el correo pendiente y, si corresponde, el anterior.';
    return true;
  } catch (err) {
    if (authFde.usuario === usuario) authFde.errorCorreo = err instanceof Error ? err.message : 'No se pudo reenviar la confirmación.';
    return false;
  } finally { authFde.guardandoCorreo = false; }
}

export const AVISO_CONSULTOR = 'Esta sección usa datos de clientes en la nube. Un administrador debe habilitarte como consultor para acceder a Trabajos, teléfono, vinculación QR y avisos.';

export function esConsultor(): boolean { return authFde.usuario?.esFde === true; }

export async function cerrarSesionEscritorio() {
  if (authFde.cerrandoSesion) return;
  const usuario = authFde.usuario;
  authFde.cerrandoSesion = true;
  authFde.error = null;
  try {
    await presenciaMovil.limpiarAntesDeSalir();
    await servicioActual.cerrarSesion();
    if (usuario === authFde.usuario) invalidarSesionEscritorio();
  } catch {
    if (usuario === authFde.usuario) {
      authFde.error = 'No se pudo cerrar la sesión. Reintenta.';
      if (usuario) void presenciaMovil.sincronizar(usuario.id);
    }
  } finally {
    authFde.cerrandoSesion = false;
  }
}

export async function generarCodigoQrReal(): Promise<string | null> {
  if (!esConsultor() || !authFde.usuario) { authFde.error = AVISO_CONSULTOR; return null; }
  const usuario = authFde.usuario;
  authFde.error = null;
  authFde.recienVinculado = false;
  const codigo = generarCodigoSeguro();
  const expiraMs = Date.now() + VIGENCIA_QR_MS;
  try {
    await servicioActual.guardarCodigo(authFde.usuario.id, codigo, new Date(expiraMs).toISOString());
    if (usuario !== authFde.usuario) return null;
    authFde.codigoActivo = {
      codigo,
      cargaQr: construirCargaQr(codigo, servicioActual.urlMovil),
      expiraMs,
    };
    authFde.segundosRestantes = Math.ceil(VIGENCIA_QR_MS / 1000);
    return codigo;
  } catch (err) {
    if (usuario !== authFde.usuario) return null;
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

export async function actualizarDispositivosVinculados() {
  const usuario = authFde.usuario;
  if (!usuario?.esFde) return;
  const dispositivos = await servicioActual.listarDispositivos(usuario.id);
  if (usuario === authFde.usuario) authFde.dispositivosReales = dispositivos;
}

export async function verificarCanjeCodigo(): Promise<boolean> {
  if (!esConsultor() || !authFde.usuario || !authFde.codigoActivo) return false;
  const usuario = authFde.usuario;
  const codigo = authFde.codigoActivo;
  const usado = await servicioActual.consultarCodigoUsado(authFde.codigoActivo.codigo);
  if (usuario !== authFde.usuario || codigo !== authFde.codigoActivo) return false;
  if (usado) {
    authFde.recienVinculado = true;
    authFde.codigoActivo = null;
    authFde.segundosRestantes = 0;
    const dispositivos = await servicioActual.listarDispositivos(usuario.id);
    if (usuario !== authFde.usuario) return false;
    authFde.dispositivosReales = dispositivos;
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

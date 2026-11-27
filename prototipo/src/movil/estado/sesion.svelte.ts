// Estado de autenticación y perfil real (Supabase Auth + public.perfiles).
import { extraerCodigoQr } from '$lib/util/codigoQr';
import { obtenerServicioMovil } from '../datos/servicio';
import type { PerfilDb, SesionAuth } from '../datos/tipos';

export const sesion = $state({
  configurado: true,
  cargando: true,
  auth: null as SesionAuth | null,
  perfil: null as PerfilDb | null,
  error: null as string | null,
});

let cancelarEscucha: (() => void) | null = null;

async function hidratarPerfil(auth: SesionAuth | null) {
  sesion.auth = auth;
  if (!auth) {
    sesion.perfil = null;
    return;
  }
  try {
    const perfil = await obtenerServicioMovil().obtenerPerfil(auth.userId);
    sesion.perfil = perfil;
    if (!perfil) {
      sesion.error = 'No encontramos tu perfil en Supabase. Contacta al administrador.';
    }
  } catch (err) {
    sesion.error = err instanceof Error ? err.message : String(err);
    sesion.perfil = null;
  }
}

export async function iniciarAuthMovil() {
  const srv = obtenerServicioMovil();
  sesion.configurado = srv.configurado;
  sesion.error = null;
  if (!srv.configurado) {
    sesion.cargando = false;
    return;
  }
  sesion.cargando = true;
  try {
    let canjeado = false;
    // Si la app se abrió con ?c=<codigo> desde la cámara del iPhone, canjea el código y limpia la URL.
    if (typeof window !== 'undefined') {
      const params = new URLSearchParams(window.location.search);
      const codigoUrl = params.get('c');
      if (codigoUrl) {
        const limpio = extraerCodigoQr(codigoUrl);
        params.delete('c');
        const nuevaUrl = `${window.location.pathname}${params.toString() ? `?${params.toString()}` : ''}${window.location.hash}`;
        window.history.replaceState({}, '', nuevaUrl);
        if (limpio) {
          const authQr = await srv.canjearCodigoQr(limpio, detectarNombreDispositivo());
          await hidratarPerfil(authQr);
          canjeado = true;
        }
      }
    }

    if (!canjeado) {
      const actual = await srv.obtenerSesion();
      await hidratarPerfil(actual);
    }
  } catch (err) {
    sesion.error = err instanceof Error ? err.message : String(err);
  } finally {
    sesion.cargando = false;
  }

  if (cancelarEscucha) cancelarEscucha();
  cancelarEscucha = srv.escucharAuth((nueva) => {
    void hidratarPerfil(nueva);
  });
}

function detectarNombreDispositivo(): string {
  if (typeof navigator === 'undefined') return 'Celular';
  const ua = navigator.userAgent;
  if (/iPhone/i.test(ua)) return 'iPhone';
  if (/iPad/i.test(ua)) return 'iPad';
  if (/Android/i.test(ua)) return 'Android';
  return 'Celular';
}

export async function canjearCodigoMovil(entrada: string, nombre?: string): Promise<boolean> {
  sesion.error = null;
  const codigo = extraerCodigoQr(entrada);
  if (!codigo) {
    sesion.error = 'Escribe un código válido de 6 a 8 caracteres.';
    return false;
  }
  try {
    const auth = await obtenerServicioMovil().canjearCodigoQr(codigo, nombre || detectarNombreDispositivo());
    await hidratarPerfil(auth);
    return Boolean(sesion.perfil);
  } catch (err) {
    sesion.error = err instanceof Error ? err.message : String(err);
    return false;
  }
}

export function detenerAuthMovil() {
  if (cancelarEscucha) {
    cancelarEscucha();
    cancelarEscucha = null;
  }
}

export async function entrarConCorreo(correo: string, contrasena: string): Promise<boolean> {
  sesion.error = null;
  if (!correo.trim() || !correo.includes('@')) {
    sesion.error = 'Escribe un correo electrónico válido.';
    return false;
  }
  if (contrasena.length < 6) {
    sesion.error = 'Escribe tu contraseña (al menos 6 caracteres).';
    return false;
  }
  try {
    const auth = await obtenerServicioMovil().iniciarSesion(correo, contrasena);
    await hidratarPerfil(auth);
    return Boolean(sesion.perfil);
  } catch (err) {
    sesion.error = err instanceof Error ? err.message : String(err);
    return false;
  }
}

export async function registrarCuentaEmpresario(
  correo: string,
  contrasena: string,
  nombre: string,
  negocio: string
): Promise<{ ok: boolean; mensaje?: string }> {
  sesion.error = null;
  if (!nombre.trim()) {
    sesion.error = 'Escribe tu nombre.';
    return { ok: false };
  }
  if (!correo.trim() || !correo.includes('@')) {
    sesion.error = 'Escribe un correo electrónico válido.';
    return { ok: false };
  }
  if (contrasena.length < 6) {
    sesion.error = 'La contraseña debe tener al menos 6 caracteres.';
    return { ok: false };
  }
  try {
    const res = await obtenerServicioMovil().registrarEmpresario(correo, contrasena, nombre, negocio);
    if (res.sesion) {
      await hidratarPerfil(res.sesion);
      return { ok: true };
    }
    return {
      ok: true,
      mensaje: 'Cuenta creada. Revisa tu correo para confirmar tu cuenta antes de iniciar sesión.',
    };
  } catch (err) {
    sesion.error = err instanceof Error ? err.message : String(err);
    return { ok: false };
  }
}

export async function enviarRecuperacion(correo: string): Promise<string | null> {
  sesion.error = null;
  if (!correo.trim() || !correo.includes('@')) {
    sesion.error = 'Escribe tu correo arriba para enviarte el enlace de recuperación.';
    return null;
  }
  try {
    await obtenerServicioMovil().recuperarContrasena(correo);
    return `Enviamos un enlace de recuperación a ${correo.trim()}.`;
  } catch (err) {
    sesion.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export async function cerrarSesionMovil() {
  sesion.error = null;
  try {
    await obtenerServicioMovil().cerrarSesion();
  } catch (err) {
    sesion.error = err instanceof Error ? err.message : String(err);
  } finally {
    sesion.auth = null;
    sesion.perfil = null;
  }
}

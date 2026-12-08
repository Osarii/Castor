import type { User } from '@supabase/supabase-js';

export type DatosCorreo = {
  correo: string;
  correoPendiente?: string;
  correoConfirmado?: boolean;
  correoGithub?: string;
  github?: string;
  avatarGithub?: string;
  nombreGithub?: string;
};

export function datosCorreo(u: User): DatosCorreo {
  const identidad = u.identities?.find(i => i.provider === 'github')?.identity_data;
  return {
    correo: u.email ?? '',
    correoPendiente: u.new_email ?? '',
    correoConfirmado: Boolean(u.email && u.email_confirmed_at),
    correoGithub: identidad?.email ?? '',
    github: identidad?.user_name ?? identidad?.preferred_username ?? '',
    nombreGithub: typeof identidad?.full_name === 'string' ? identidad.full_name : undefined,
    avatarGithub: typeof identidad?.avatar_url === 'string' && /^https:\/\/avatars\.githubusercontent\.com\//.test(identidad.avatar_url) ? identidad.avatar_url : undefined,
  };
}

export function estadoCorreo(u: DatosCorreo): string {
  if (u.correoPendiente) return 'Cambio pendiente de confirmación';
  if (!u.correo) return 'Sin correo vinculado';
  if (u.correo === u.correoGithub) return u.correoConfirmado ? 'Correo de GitHub · confirmado' : 'Correo de GitHub';
  return u.correoConfirmado ? 'Correo confirmado' : 'Correo sin confirmar';
}

export function urlConfirmacionCorreo(valor: string): string | undefined {
  if (!valor.trim()) return undefined;
  try {
    const u = new URL(valor);
    if (u.protocol === 'https:' && !u.username && !u.password && !u.search && !u.hash &&
        u.hostname !== 'localhost' && !u.hostname.endsWith('.localhost') &&
        u.hostname !== '[::1]' && !/^127\./.test(u.hostname)) return u.href;
  } catch { /* La configuración incompleta se explica antes de enviar. */ }
  throw new Error('La página de confirmación de correo configurada no es válida. Usa una URL HTTPS sin credenciales, parámetros ni fragmentos, fuera de localhost. Consulta docs/correo.md.');
}

export function errorCorreo(error: { code?: string; status?: number }): string {
  if (error.status === 429 || error.code === 'over_email_send_rate_limit' || error.code === 'over_request_rate_limit')
    return 'Se alcanzó el límite de envíos. Espera antes de reintentar; si continúa, pide que revisen los límites y el SMTP del proyecto.';
  if (error.code === 'email_address_not_authorized')
    return 'El servicio solo permite destinatarios autorizados. La administración debe configurar un SMTP propio para enviar a tu correo.';
  if (error.code === 'email_exists' || error.code === 'user_already_exists')
    return 'Ese correo pertenece a otra cuenta. Usa otro correo o consulta con la administración.';
  return 'No se pudo completar la solicitud. Revisa la conexión y el correo; si continúa, pide que revisen la configuración de envío.';
}

const avisosEnMemoria = new Set<string>();
export function tomarAvisoCorreo(id: string, almacenamiento?: Pick<Storage, 'getItem' | 'setItem'>): boolean {
  const clave = `quimera-aviso-correo-v1:${id}`;
  if (avisosEnMemoria.has(clave)) return false;
  avisosEnMemoria.add(clave);
  try {
    if (almacenamiento?.getItem(clave)) return false;
    almacenamiento?.setItem(clave, '1');
  } catch { /* Sin almacenamiento, una sola vez durante esta ejecución. */ }
  return true;
}

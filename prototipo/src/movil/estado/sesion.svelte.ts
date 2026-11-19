// Estado de sesión y rol para la app móvil de Castor (empresario o FDE).

export type RolMovil = 'empresario' | 'fde';

export type UsuarioMovil = {
  rol: RolMovil;
  nombre: string;
  empresa?: string;
  correo?: string;
  vinculadoPorQr?: boolean;
};

export const CLAVE_SESION = 'castor-movil-sesion';

export const USUARIO_EMPRESARIO_PRUEBA: UsuarioMovil = {
  rol: 'empresario',
  nombre: 'María Fonseca',
  empresa: 'Ferretería La Esquina',
  correo: 'maria@laesquina.example',
};

export const USUARIO_FDE_PRUEBA: UsuarioMovil = {
  rol: 'fde',
  nombre: 'Jared',
  vinculadoPorQr: true,
};

function leerGuardada(): UsuarioMovil | null {
  try {
    const crudo = localStorage.getItem(CLAVE_SESION);
    if (!crudo) return null;
    const dato = JSON.parse(crudo) as Partial<UsuarioMovil>;
    if ((dato.rol === 'empresario' || dato.rol === 'fde') && typeof dato.nombre === 'string' && dato.nombre) {
      return {
        rol: dato.rol,
        nombre: dato.nombre,
        empresa: typeof dato.empresa === 'string' ? dato.empresa : undefined,
        correo: typeof dato.correo === 'string' ? dato.correo : undefined,
        vinculadoPorQr: Boolean(dato.vinculadoPorQr),
      };
    }
  } catch {
    // Sin acceso a localStorage (modo privado o entorno de pruebas)
  }
  return null;
}

function guardar(usuario: UsuarioMovil | null) {
  try {
    if (!usuario) localStorage.removeItem(CLAVE_SESION);
    else localStorage.setItem(CLAVE_SESION, JSON.stringify(usuario));
  } catch {
    // Ignora cuotas o bloqueo de almacenamiento
  }
}

export const sesion = $state({
  usuario: leerGuardada() as UsuarioMovil | null,
});

export function cargarSesionGuardada(): UsuarioMovil | null {
  sesion.usuario = leerGuardada();
  return sesion.usuario;
}

export function entrarEmpresarioPrueba(): UsuarioMovil {
  const u = { ...USUARIO_EMPRESARIO_PRUEBA };
  sesion.usuario = u;
  guardar(u);
  return u;
}

export function entrarFdePrueba(): UsuarioMovil {
  const u = { ...USUARIO_FDE_PRUEBA };
  sesion.usuario = u;
  guardar(u);
  return u;
}

export function entrarEmpresarioCorreo(
  correo: string,
  contrasena: string
): { ok: true; usuario: UsuarioMovil } | { ok: false; error: string } {
  const mail = correo.trim();
  if (!mail || !mail.includes('@') || !mail.includes('.')) {
    return { ok: false, error: 'Escribe un correo válido, por ejemplo nombre@negocio.com.' };
  }
  if (contrasena.trim().length < 4) {
    return { ok: false, error: 'Escribe tu contraseña (al menos 4 caracteres).' };
  }
  const base = mail.split('@')[0].replace(/[._-]+/g, ' ').trim();
  const nombre = base
    ? base
        .split(/\s+/)
        .map((p) => p.charAt(0).toUpperCase() + p.slice(1))
        .join(' ')
    : 'Empresario';
  const u: UsuarioMovil = {
    rol: 'empresario',
    nombre,
    empresa: 'Tu negocio',
    correo: mail,
  };
  sesion.usuario = u;
  guardar(u);
  return { ok: true, usuario: u };
}

export function entrarFdeConQr(nombre = 'Jared'): UsuarioMovil {
  const u: UsuarioMovil = {
    rol: 'fde',
    nombre: nombre.trim() || 'Jared',
    vinculadoPorQr: true,
  };
  sesion.usuario = u;
  guardar(u);
  return u;
}

export function cambiarRolMovil(): UsuarioMovil {
  if (sesion.usuario?.rol === 'empresario') {
    return entrarFdePrueba();
  }
  return entrarEmpresarioPrueba();
}

export function cerrarSesionMovil() {
  sesion.usuario = null;
  guardar(null);
}

import { beforeEach, describe, expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

// Almacenamiento en memoria para simular localStorage en bun test
const store = new Map<string, string>();
(globalThis as any).localStorage = {
  getItem: (k: string) => (store.has(k) ? store.get(k)! : null),
  setItem: (k: string, v: string) => { store.set(k, v); },
  removeItem: (k: string) => { store.delete(k); },
  clear: () => { store.clear(); },
};

const {
  CLAVE_SESION,
  cambiarRolMovil,
  cargarSesionGuardada,
  cerrarSesionMovil,
  entrarEmpresarioCorreo,
  entrarEmpresarioPrueba,
  entrarFdeConQr,
  entrarFdePrueba,
  sesion,
} = await import('./sesion.svelte');

describe('estado de sesión y rol móvil', () => {
  beforeEach(() => {
    store.clear();
    sesion.usuario = null;
  });

  test('entrarEmpresarioPrueba entra como María Fonseca y guarda en localStorage', () => {
    const u = entrarEmpresarioPrueba();
    expect(u.rol).toBe('empresario');
    expect(u.nombre).toBe('María Fonseca');
    expect(u.empresa).toBe('Ferretería La Esquina');
    expect(sesion.usuario?.nombre).toBe('María Fonseca');
    expect(store.has(CLAVE_SESION)).toBe(true);

    sesion.usuario = null;
    const recuperado = cargarSesionGuardada();
    expect(recuperado?.rol).toBe('empresario');
    expect(recuperado?.nombre).toBe('María Fonseca');
  });

  test('entrarFdePrueba entra como Jared vinculado por QR', () => {
    const u = entrarFdePrueba();
    expect(u.rol).toBe('fde');
    expect(u.nombre).toBe('Jared');
    expect(u.vinculadoPorQr).toBe(true);
  });

  test('entrarEmpresarioCorreo valida correo y contraseña antes de iniciar sesión', () => {
    const malCorreo = entrarEmpresarioCorreo('sin-arroba', '123456');
    expect(malCorreo.ok).toBe(false);

    const malaClave = entrarEmpresarioCorreo('ana@tienda.com', '12');
    expect(malaClave.ok).toBe(false);

    const bien = entrarEmpresarioCorreo('carlos.ruiz@tienda.com', 'secreta');
    expect(bien.ok).toBe(true);
    if (bien.ok) {
      expect(bien.usuario.rol).toBe('empresario');
      expect(bien.usuario.nombre).toBe('Carlos Ruiz');
      expect(bien.usuario.correo).toBe('carlos.ruiz@tienda.com');
    }
  });

  test('entrarFdeConQr, cambiarRolMovil y cerrarSesionMovil actualizan estado y almacenamiento', () => {
    entrarFdeConQr('Jared');
    expect(sesion.usuario?.rol).toBe('fde');

    cambiarRolMovil();
    expect(sesion.usuario?.rol).toBe('empresario');

    cambiarRolMovil();
    expect(sesion.usuario?.rol).toBe('fde');

    cerrarSesionMovil();
    expect(sesion.usuario).toBeNull();
    expect(store.has(CLAVE_SESION)).toBe(false);
  });
});

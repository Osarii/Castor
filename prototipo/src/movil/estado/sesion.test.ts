import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicioMovil, restablecerServicioMovil } from '../datos/servicio';
import type { PerfilDb, ServicioMovil, SesionAuth } from '../datos/tipos';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  canjearCodigoMovil,
  cerrarSesionMovil,
  detenerAuthMovil,
  entrarConCorreo,
  enviarRecuperacion,
  iniciarAuthMovil,
  registrarCuentaEmpresario,
  sesion,
} = await import('./sesion.svelte');

function crearDobleAuth(opciones?: { configurado?: boolean; perfil?: PerfilDb | null }): ServicioMovil {
  let authActual: SesionAuth | null = null;
  const perfil = opciones?.perfil ?? {
    id: 'u-1',
    rol: 'empresario',
    nombre: 'Laura Gómez',
    negocio: 'Panadería Sol',
    creado: new Date().toISOString(),
  };

  return {
    configurado: opciones?.configurado ?? true,
    async obtenerSesion() { return authActual; },
    escucharAuth() { return () => {}; },
    async iniciarSesion(correo, contrasena) {
      if (contrasena === 'malclave') throw new Error('Correo o contraseña incorrectos.');
      authActual = { userId: perfil?.id ?? 'u-1', correo };
      return authActual;
    },
    async canjearCodigoQr(codigo) {
      if (codigo !== 'K7M4P9X2') throw new Error('Código inválido o vencido.');
      authActual = { userId: perfil?.id ?? 'u-1', correo: 'fde@castor.com' };
      return authActual;
    },
    async registrarEmpresario(correo) {
      authActual = { userId: perfil?.id ?? 'u-1', correo };
      return { sesion: authActual, requiereConfirmacion: false };
    },
    async recuperarContrasena() {},
    async cerrarSesion() { authActual = null; },
    async obtenerPerfil() { return perfil; },
    async listarTrabajos() { return []; },
    async crearTrabajoEmpresario() { throw new Error('no usado'); },
    async crearTrabajoFde() { throw new Error('no usado'); },
    async aceptarTrabajoFde() { throw new Error('no usado'); },
    async renombrarTrabajo() { throw new Error('no usado'); },
    async aceptarPropuestaEmpresario() { throw new Error('no usado'); },
    async listarEventos() { return []; },
    async crearEvento() { throw new Error('no usado'); },
    async subirAudio() { throw new Error('no usado'); },
    async borrarAudio() {},
    async listarAvisos() { return []; },
    async resolverAviso() { throw new Error('no usado'); },
    suscribirAvisos() { return () => {}; },
    async listarDispositivos() { return []; },
    async desvincularDispositivo() {},
    async crearLanzamiento() { throw new Error('no usado'); },
    async obtenerUltimoLanzamiento() { return null; },
  };
}

describe('estado de sesión real (con doble en memoria)', () => {
  beforeEach(() => {
    detenerAuthMovil();
    sesion.configurado = true;
    sesion.cargando = false;
    sesion.auth = null;
    sesion.perfil = null;
    sesion.error = null;
  });

  afterEach(() => {
    detenerAuthMovil();
    restablecerServicioMovil();
  });

  test('iniciarAuthMovil marca configurado=false cuando falta Supabase', async () => {
    configurarServicioMovil(crearDobleAuth({ configurado: false }));
    await iniciarAuthMovil();
    expect(sesion.configurado).toBe(false);
    expect(sesion.cargando).toBe(false);
    expect(sesion.perfil).toBeNull();
  });

  test('entrarConCorreo carga el perfil y el rol desde perfiles', async () => {
    configurarServicioMovil(crearDobleAuth());
    const mal = await entrarConCorreo('correo-invalido', '123456');
    expect(mal).toBe(false);
    expect(sesion.error).toContain('correo electrónico');

    const ok = await entrarConCorreo('laura@sol.com', 'secreta123');
    expect(ok).toBe(true);
    expect(sesion.perfil?.rol).toBe('empresario');
    expect(sesion.perfil?.nombre).toBe('Laura Gómez');

    await cerrarSesionMovil();
    expect(sesion.perfil).toBeNull();
    expect(sesion.auth).toBeNull();
  });

  test('registrarCuentaEmpresario y enviarRecuperacion validan y delegan al servicio', async () => {
    configurarServicioMovil(crearDobleAuth());
    const reg = await registrarCuentaEmpresario('laura@sol.com', 'secreta123', 'Laura', 'Panadería Sol');
    expect(reg.ok).toBe(true);
    expect(sesion.perfil?.id).toBe('u-1');

    const msg = await enviarRecuperacion('laura@sol.com');
    expect(msg).toContain('laura@sol.com');
  });

  test('canjearCodigoMovil valida formato y canjea código QR de FDE', async () => {
    configurarServicioMovil(
      crearDobleAuth({
        perfil: { id: 'fde-1', rol: 'fde', nombre: 'Consultor', negocio: '', creado: new Date().toISOString() },
      })
    );

    expect(await canjearCodigoMovil('123')).toBe(false);
    expect(sesion.error).toContain('6 a 8 caracteres');

    expect(await canjearCodigoMovil('https://app.castor.com/movil.html?c=k7m4p9x2')).toBe(true);
    expect(sesion.perfil?.rol).toBe('fde');
  });
});

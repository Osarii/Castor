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
      authActual = { userId: perfil?.id ?? 'u-1', correo: 'fde@quimera.example' };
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

    expect(await canjearCodigoMovil('https://app.quimera.example/movil.html?c=k7m4p9x2')).toBe(true);
    expect(sesion.perfil?.rol).toBe('fde');
  });

  test('un perfil anterior no reemplaza la sesión nueva si llega tarde', async () => {
    const doble = crearDobleAuth();
    let emitir: ((auth: SesionAuth | null) => void) | undefined;
    const resolver = new Map<string, (perfil: PerfilDb | null) => void>();
    doble.escucharAuth = (callback) => { emitir = callback; return () => {}; };
    doble.obtenerPerfil = (id) => new Promise((resolve) => { resolver.set(id, resolve); });
    configurarServicioMovil(doble);
    await iniciarAuthMovil();

    emitir?.({ userId: 'anterior', correo: 'anterior@ejemplo.com' });
    emitir?.({ userId: 'actual', correo: 'actual@ejemplo.com' });
    resolver.get('actual')?.({ id: 'actual', rol: 'fde', nombre: 'Actual', negocio: '', creado: '2026-01-01' });
    await Promise.resolve();
    resolver.get('anterior')?.({ id: 'anterior', rol: 'empresario', nombre: 'Anterior', negocio: '', creado: '2026-01-01' });
    await Promise.resolve();
    expect(sesion.auth?.userId).toBe('actual');
    expect(sesion.perfil?.id).toBe('actual');
  });

  test('detener autenticación durante la carga impide restaurar la sesión y suscribirse', async () => {
    const doble = crearDobleAuth();
    let resolverSesion: ((auth: SesionAuth | null) => void) | undefined;
    let suscripciones = 0;
    doble.obtenerSesion = () => new Promise((resolve) => { resolverSesion = resolve; });
    doble.escucharAuth = () => { suscripciones++; return () => {}; };
    configurarServicioMovil(doble);

    const inicio = iniciarAuthMovil();
    detenerAuthMovil();
    resolverSesion?.({ userId: 'u-1', correo: 'laura@sol.com' });
    await inicio;
    expect(sesion.auth).toBeNull();
    expect(sesion.perfil).toBeNull();
    expect(sesion.cargando).toBe(false);
    expect(suscripciones).toBe(0);
  });

  test('cerrar sesión invalida una carga inicial que aún espera respuesta', async () => {
    const doble = crearDobleAuth();
    let resolverSesion: ((auth: SesionAuth | null) => void) | undefined;
    doble.obtenerSesion = () => new Promise((resolve) => { resolverSesion = resolve; });
    configurarServicioMovil(doble);

    const inicio = iniciarAuthMovil();
    await cerrarSesionMovil();
    resolverSesion?.({ userId: 'u-1', correo: 'laura@sol.com' });
    await inicio;
    expect(sesion.auth).toBeNull();
    expect(sesion.perfil).toBeNull();
  });

  test('la escucha de autenticación sigue activa tras cerrar y volver a entrar', async () => {
    const doble = crearDobleAuth();
    let emitir: ((auth: SesionAuth | null) => void) | undefined;
    let cancelaciones = 0;
    doble.escucharAuth = (callback) => {
      emitir = callback;
      return () => { cancelaciones++; };
    };
    configurarServicioMovil(doble);
    await iniciarAuthMovil();
    await cerrarSesionMovil();
    expect(cancelaciones).toBe(1);

    emitir?.({ userId: 'u-1', correo: 'laura@sol.com' });
    await Promise.resolve();
    expect(sesion.perfil?.id).toBe('u-1');
  });
});

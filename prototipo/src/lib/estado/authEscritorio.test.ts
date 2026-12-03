import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { construirCargaQr, extraerCodigoQr, generarCodigoSeguro } from '$lib/util/codigoQr';
import type { DispositivoReal, ServicioAuthEscritorio } from './authEscritorio.svelte';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  actualizarCuentaRegresivaQr,
  authFde,
  cerrarSesionEscritorio,
  configurarServicioAuthEscritorio,
  desvincularDispositivoReal,
  entrarConGithub,
  cancelarAccesoGithub,
  cambiarCorreoEscritorio,
  actualizarCorreoEscritorio,
  reenviarCorreoEscritorio,
  iniciarAuthEscritorio,
  generarCodigoQrReal,
  restablecerServicioAuthEscritorio,
  verificarCanjeCodigo,
} = await import('./authEscritorio.svelte');

function crearDobleEscritorio(opciones?: { rol?: 'fde' | 'empresario'; urlMovil?: string }) {
  let usado = false;
  let ultimoCodigo = '';
  const dispositivos: DispositivoReal[] = [];
  let sesion = false;
  let consultas = 0;
  let actualizaciones = 0;
  const usuario = { id: 'fde-1', correo: 'fde@quimera.example', nombre: 'Usuario de Quimera', esFde: (opciones?.rol ?? 'fde') === 'fde' };

  const servicio: ServicioAuthEscritorio = {
    configurado: true,
    urlMovil: opciones?.urlMovil ?? 'https://quimera.example/movil.html',
    async obtenerSesionFde() { return sesion ? { ...usuario } : null; },
    async iniciarSesionGithub() { sesion = true; },
    async actualizarCorreo(correo) { actualizaciones++; return { correo: usuario.correo, correoPendiente: correo }; },
    async obtenerCorreo() { return { ...usuario }; },
    async reenviarCorreo() {},
    async cerrarSesion() { sesion = false; },
    async guardarCodigo(_uid, codigo) {
      ultimoCodigo = codigo;
      usado = false;
    },
    async consultarCodigoUsado(codigo) {
      return codigo === ultimoCodigo && usado;
    },
    async listarDispositivos() {
      consultas++;
      return [...dispositivos];
    },
    async eliminarDispositivo(id) {
      const idx = dispositivos.findIndex((d) => d.id === id);
      if (idx !== -1) dispositivos.splice(idx, 1);
    },
  };

  return {
    servicio,
    consultas: () => consultas,
    actualizaciones: () => actualizaciones,
    marcarCanjeado() {
      usado = true;
      dispositivos.unshift({ id: 'dev-1', nombre: 'iPhone', vinculado: new Date().toISOString() });
    },
  };
}

describe('utilidades criptográficas de código QR', () => {
  test('generarCodigoSeguro crea 8 caracteres sin ambiguos (0, O, 1, I)', () => {
    for (let i = 0; i < 20; i++) {
      const c = generarCodigoSeguro();
      expect(c.length).toBe(8);
      expect(/[01OI]/.test(c)).toBe(false);
    }
  });

  test('construirCargaQr usa solo el código cuando la URL no cabe en el QR', () => {
    const larga = 'https://un-dominio-muy-largo-de-prueba.trycloudflare.com/movil.html';
    expect(construirCargaQr('K7M4P9X2', larga)).toBe('K7M4P9X2');
    expect(new TextEncoder().encode(construirCargaQr('K7M4P9X2', 'https://c.app/m')).length).toBeLessThanOrEqual(53);
  });

  test('construirCargaQr y extraerCodigoQr funcionan con URL y con código directo', () => {
    const url = construirCargaQr('K7M4P9X2', 'https://quimera.example/movil.html');
    expect(url).toBe('https://quimera.example/movil.html?c=K7M4P9X2');
    expect(extraerCodigoQr(url)).toBe('K7M4P9X2');

    expect(construirCargaQr('K7M4P9X2', '')).toBe('K7M4P9X2');
    expect(extraerCodigoQr('k7m4-p9x2')).toBe('K7M4P9X2');
    expect(extraerCodigoQr('123')).toBeNull();
  });
});

describe('login FDE de escritorio y vinculación QR real (doble en memoria)', () => {
  beforeEach(() => {
    authFde.configurado = true;
    authFde.cargando = false;
    authFde.usuario = null;
    authFde.codigoActivo = null;
    authFde.segundosRestantes = 0;
    authFde.recienVinculado = false;
    authFde.dispositivosReales = [];
    authFde.error = null;
    authFde.errorCorreo = null; authFde.mensajeCorreo = null; authFde.guardandoCorreo = false; authFde.esperandoGithub = false;
  });

  afterEach(() => {
    restablecerServicioAuthEscritorio();
  });

  test('admite cuentas sin rol FDE sin consultar dispositivos ni generar QR', async () => {
    const doble = crearDobleEscritorio({ rol: 'empresario' });
    configurarServicioAuthEscritorio(doble.servicio);

    const ok = await entrarConGithub();
    expect(ok).toBe(true);
    expect(authFde.usuario?.esFde).toBe(false);
    expect(doble.consultas()).toBe(0);
    expect(await generarCodigoQrReal()).toBeNull();
    expect(await desvincularDispositivoReal('ajeno')).toBe(false);
    expect(authFde.error).toContain('administrador');
  });

  test('genera código, detecta vencimiento, detecta canje y desvincula dispositivo', async () => {
    const doble = crearDobleEscritorio();
    configurarServicioAuthEscritorio(doble.servicio);

    expect(await entrarConGithub()).toBe(true);
    const codigo = await generarCodigoQrReal();
    expect(codigo?.length).toBe(8);
    expect(authFde.codigoActivo?.cargaQr).toContain(`?c=${codigo}`);
    expect(authFde.segundosRestantes).toBe(120);

    // Simula vencimiento moviendo expiraMs al pasado
    authFde.codigoActivo!.expiraMs = Date.now() - 1000;
    actualizarCuentaRegresivaQr();
    expect(authFde.segundosRestantes).toBe(0);

    // Genera uno nuevo y detecta el canje
    await generarCodigoQrReal();
    expect(await verificarCanjeCodigo()).toBe(false);

    doble.marcarCanjeado();
    expect(await verificarCanjeCodigo()).toBe(true);
    expect(authFde.recienVinculado).toBe(true);
    expect(authFde.dispositivosReales.length).toBe(1);

    expect(await desvincularDispositivoReal('dev-1')).toBe(true);
    expect(authFde.dispositivosReales.length).toBe(0);

    await cerrarSesionEscritorio();
    expect(authFde.usuario).toBeNull();
  });
});


describe('estados OAuth, sesión y correo de escritorio', () => {
  afterEach(() => { restablecerServicioAuthEscritorio(); authFde.usuario = null; });
  test('evita cierres simultáneos y permite reintentar sin perder la sesión si falla', async () => {
    const doble = crearDobleEscritorio({ rol: 'empresario' });
    const cerrar = doble.servicio.cerrarSesion;
    let llamadas = 0;
    let rechazar!: (error: Error) => void;
    doble.servicio.cerrarSesion = () => new Promise<void>((_, reject) => {
      llamadas++;
      rechazar = reject;
    });
    configurarServicioAuthEscritorio(doble.servicio);
    await entrarConGithub();
    const usuario = authFde.usuario;

    const pendiente = cerrarSesionEscritorio();
    expect(authFde.cerrandoSesion).toBe(true);
    await cerrarSesionEscritorio();
    expect(llamadas).toBe(1);
    rechazar(new Error('Sin conexión'));
    await pendiente;
    expect(authFde.cerrandoSesion).toBe(false);
    expect(authFde.usuario).toBe(usuario);
    expect(authFde.error).toContain('No se pudo cerrar la sesión');

    doble.servicio.cerrarSesion = cerrar;
    await cerrarSesionEscritorio();
    expect(authFde.cerrandoSesion).toBe(false);
    expect(authFde.usuario).toBeNull();
    expect(authFde.error).toBeNull();
  });

  test('restaura una sesión existente sin iniciar OAuth', async () => {
    const doble = crearDobleEscritorio({ rol: 'empresario' });
    await doble.servicio.iniciarSesionGithub(new AbortController().signal, () => {});
    doble.servicio.iniciarSesionGithub = async () => { throw new Error('No debe abrir OAuth'); };
    configurarServicioAuthEscritorio(doble.servicio);
    await iniciarAuthEscritorio();
    expect(authFde.usuario?.esFde).toBe(false);
    expect(doble.consultas()).toBe(0);
  });
  test('espera, evita intentos duplicados y cancela sin error ni sesión', async () => {
    const doble = crearDobleEscritorio();
    let llamadas = 0;
    doble.servicio.iniciarSesionGithub = (signal) => new Promise((_, reject) => {
      llamadas++;
      signal.addEventListener('abort', () => reject(new Error('Cancelado')), { once: true });
    });
    configurarServicioAuthEscritorio(doble.servicio);
    const pendiente = entrarConGithub();
    expect(authFde.esperandoGithub).toBe(true);
    expect(await entrarConGithub()).toBe(false);
    expect(llamadas).toBe(1);
    cancelarAccesoGithub();
    expect(await pendiente).toBe(false);
    expect(authFde.esperandoGithub).toBe(false);
    expect(authFde.error).toBeNull();
    expect(authFde.usuario).toBeNull();
  });
  test('muestra errores de puerto y permite reintentar', async () => {
    const doble = crearDobleEscritorio();
    const iniciar = doble.servicio.iniciarSesionGithub;
    doble.servicio.iniciarSesionGithub = async () => { throw new Error('El puerto 47613 está ocupado.'); };
    configurarServicioAuthEscritorio(doble.servicio);
    expect(await entrarConGithub()).toBe(false);
    expect(authFde.error).toContain('47613');
    expect(authFde.esperandoGithub).toBe(false);
    doble.servicio.iniciarSesionGithub = iniciar;
    expect(await entrarConGithub()).toBe(true);
  });
  test('fallar dispositivos no bloquea la entrada del consultor', async () => {
    const doble = crearDobleEscritorio();
    doble.servicio.listarDispositivos = async () => { throw new Error('Sin red'); };
    configurarServicioAuthEscritorio(doble.servicio);
    expect(await entrarConGithub()).toBe(true);
    expect(authFde.usuario?.esFde).toBe(true);
  });
  test('valida el correo y mantiene el actual hasta la confirmación', async () => {
    const doble = crearDobleEscritorio();
    configurarServicioAuthEscritorio(doble.servicio);
    await entrarConGithub();
    expect(await cambiarCorreoEscritorio('no válido')).toBe(false);
    expect(await cambiarCorreoEscritorio(authFde.usuario!.correo)).toBe(false);
    expect(doble.actualizaciones()).toBe(0);
    expect(await cambiarCorreoEscritorio(' nuevo@quimera.example ')).toBe(true);
    expect(authFde.usuario?.correo).toBe('fde@quimera.example');
    expect(authFde.mensajeCorreo).toContain('confirmar');
    expect(doble.actualizaciones()).toBe(1);
    expect(authFde.usuario?.correoPendiente).toBe('nuevo@quimera.example');
    expect(await cambiarCorreoEscritorio('NUEVO@quimera.example')).toBe(false);
    expect(doble.actualizaciones()).toBe(1);
    let enviado = '';
    doble.servicio.reenviarCorreo = async correo => { enviado = correo; };
    expect(await reenviarCorreoEscritorio()).toBe(true);
    expect(enviado).toBe('nuevo@quimera.example');
    doble.servicio.obtenerCorreo = async () => ({ id: 'fde-1', correo: enviado, correoPendiente: '', correoConfirmado: true });
    expect(await actualizarCorreoEscritorio()).toBe(true);
    expect(authFde.usuario?.correo).toBe(enviado);
    expect(authFde.usuario?.correoPendiente).toBe('');
    expect(await reenviarCorreoEscritorio()).toBe(false);
  });
  test('restaura pendientes desde Auth y conserva datos si falla la actualización o el reenvío', async () => {
    const doble = crearDobleEscritorio();
    doble.servicio.obtenerSesionFde = async () => ({ id:'fde-1', nombre:'Persona', esFde:false, correo:'actual@ejemplo.com', correoPendiente:'nuevo@ejemplo.com' });
    configurarServicioAuthEscritorio(doble.servicio);
    await iniciarAuthEscritorio();
    expect(authFde.usuario?.correoPendiente).toBe('nuevo@ejemplo.com');
    doble.servicio.obtenerCorreo = async () => { throw new Error('Sin conexión'); };
    expect(await actualizarCorreoEscritorio()).toBe(false);
    expect(authFde.usuario?.correo).toBe('actual@ejemplo.com');
    doble.servicio.reenviarCorreo = async () => { throw new Error('Se alcanzó el límite de envíos'); };
    expect(await reenviarCorreoEscritorio()).toBe(false);
    expect(authFde.errorCorreo).toContain('límite');
    expect(authFde.usuario?.correoPendiente).toBe('nuevo@ejemplo.com');
    expect(authFde.guardandoCorreo).toBe(false);
  });
  test('descarta respuestas tardías y bloquea solicitudes duplicadas', async () => {
    const doble = crearDobleEscritorio();
    configurarServicioAuthEscritorio(doble.servicio);
    await entrarConGithub();
    let terminar!: (u: { correo:string; correoPendiente:string }) => void;
    doble.servicio.actualizarCorreo = () => new Promise(resolve => { terminar = resolve; });
    const solicitud = cambiarCorreoEscritorio('nuevo@ejemplo.com');
    expect(await cambiarCorreoEscritorio('otro@ejemplo.com')).toBe(false);
    await cerrarSesionEscritorio();
    terminar({ correo:'actual@ejemplo.com', correoPendiente:'nuevo@ejemplo.com' });
    expect(await solicitud).toBe(false);
    expect(authFde.usuario).toBeNull();
    expect(authFde.mensajeCorreo).toBeNull();
    await entrarConGithub();
    let actualizar!: (u: { id:string; correo:string }) => void;
    doble.servicio.obtenerCorreo = () => new Promise(resolve => { actualizar = resolve; });
    const consulta = actualizarCorreoEscritorio();
    expect(await actualizarCorreoEscritorio()).toBe(false);
    await cerrarSesionEscritorio();
    actualizar({ id:'fde-1', correo:'viejo@ejemplo.com' });
    expect(await consulta).toBe(false);
    expect(authFde.usuario).toBeNull();
  });
  test('un error de correo tardío no aparece al volver a entrar con la misma cuenta', async () => {
    const doble = crearDobleEscritorio();
    configurarServicioAuthEscritorio(doble.servicio);
    await entrarConGithub();
    let rechazar!: (error: Error) => void;
    doble.servicio.actualizarCorreo = () => new Promise((_resolve, reject) => { rechazar = reject; });
    const solicitud = cambiarCorreoEscritorio('nuevo@ejemplo.com');
    await cerrarSesionEscritorio();
    await entrarConGithub();
    rechazar(new Error('Error de la sesión anterior'));
    expect(await solicitud).toBe(false);
    expect(authFde.usuario?.id).toBe('fde-1');
    expect(authFde.errorCorreo).toBeNull();
  });
  test('termina el canje final sin cancelar una sesión que ya se está guardando', async () => {
    const doble = crearDobleEscritorio();
    const iniciar = doble.servicio.iniciarSesionGithub;
    let finalizar!: () => void;
    let senal!: AbortSignal;
    doble.servicio.iniciarSesionGithub = async (signal, alIntercambiar) => {
      senal = signal;
      alIntercambiar();
      await new Promise<void>((resolve) => { finalizar = resolve; });
      await iniciar(signal, alIntercambiar);
    };
    configurarServicioAuthEscritorio(doble.servicio);
    const pendiente = entrarConGithub();
    expect(authFde.completandoGithub).toBe(true);
    cancelarAccesoGithub();
    expect(senal.aborted).toBe(false);
    finalizar();
    expect(await pendiente).toBe(true);
    expect(authFde.completandoGithub).toBe(false);
  });
  test('correo y cierre de sesión fallidos conservan la sesión', async () => {
    const doble = crearDobleEscritorio();
    configurarServicioAuthEscritorio(doble.servicio);
    await entrarConGithub();
    doble.servicio.actualizarCorreo = async () => { throw new Error('No se pudo solicitar el cambio.'); };
    expect(await cambiarCorreoEscritorio('otro@quimera.example')).toBe(false);
    expect(authFde.errorCorreo).toContain('No se pudo');
    expect(authFde.guardandoCorreo).toBe(false);
    doble.servicio.cerrarSesion = async () => { throw new Error('Sin red'); };
    await cerrarSesionEscritorio();
    expect(authFde.usuario).not.toBeNull();
    expect(authFde.error).toContain('cerrar');
  });
});

test('una restauración pendiente no resucita la sesión después de salir', async () => {
  const doble = crearDobleEscritorio();
  let resolver!: (u: Awaited<ReturnType<ServicioAuthEscritorio['obtenerSesionFde']>>) => void;
  doble.servicio.obtenerSesionFde = () => new Promise(r => { resolver = r; });
  configurarServicioAuthEscritorio(doble.servicio);
  try {
    const pendiente = iniciarAuthEscritorio();
    await cerrarSesionEscritorio();
    resolver({ id: 'A', nombre: 'Anterior', correo: 'a@ejemplo.com', esFde: true });
    await pendiente;
    expect(authFde.usuario).toBeNull();
    expect(authFde.dispositivosReales).toEqual([]);
  } finally { restablecerServicioAuthEscritorio(); authFde.usuario = null; }
});

import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicioMovil, restablecerServicioMovil } from '../datos/servicio';
import type { AvisoDb, DispositivoDb, EventoTrabajoDb, ServicioMovil, TrabajoDb } from '../datos/tipos';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  aceptarTrabajoFdeActual,
  abrirTrabajoFde,
  cargarDatosFde,
  crearLanzamientoFde,
  crearTrabajoDesdeHojaFde,
  desvincularDispositivoFde,
  enviarInstruccionFde,
  fde,
  reiniciarEstadoFde,
  resolverAvisoFde,
} = await import('./fde.svelte');

function crearDobleFde() {
  const trabajos: TrabajoDb[] = [
    {
      id: 't-abierto',
      empresario_id: 'emp-1',
      fde_id: null,
      titulo: 'Inventario en tienda',
      resumen: 'Quieren controlar existencias',
      estado: 'recibido',
      reparaciones: 0,
      creado: new Date().toISOString(),
      actualizado: new Date().toISOString(),
    },
  ];
  const eventos: EventoTrabajoDb[] = [];
  const avisos: AvisoDb[] = [];
  const dispositivos: DispositivoDb[] = [
    { id: 'd-1', usuario_id: 'fde-1', nombre: 'iPhone de trabajo', vinculado: new Date().toISOString() },
  ];
  let onAviso: ((a: AvisoDb) => void) | null = null;
  let onEstado: ((conectado: boolean) => void) | undefined;

  const servicio: ServicioMovil = {
    configurado: true,
    async obtenerSesion() { return null; },
    escucharAuth() { return () => {}; },
    async iniciarSesion() { throw new Error('no usado'); },
    async canjearCodigoQr() { throw new Error('no usado'); },
    async registrarEmpresario() { throw new Error('no usado'); },
    async recuperarContrasena() {},
    async cerrarSesion() {},
    async obtenerPerfil() { return null; },
    async listarTrabajos() { return [...trabajos]; },
    async crearTrabajoEmpresario() { throw new Error('no usado'); },
    async crearTrabajoFde(userId, cliente, titulo) {
      const t: TrabajoDb = {
        id: `t-${trabajos.length + 1}`,
        empresario_id: userId,
        fde_id: userId,
        titulo: titulo ? `${cliente} · ${titulo}` : `Trabajo para ${cliente}`,
        resumen: '',
        estado: 'revision',
        reparaciones: 0,
        creado: new Date().toISOString(),
        actualizado: new Date().toISOString(),
      };
      trabajos.unshift(t);
      return t;
    },
    async aceptarTrabajoFde(trabajoId, fdeId) {
      const t = trabajos.find((x) => x.id === trabajoId)!;
      t.fde_id = fdeId;
      t.estado = 'revision';
      eventos.push({ id: `ev-${eventos.length + 1}`, trabajo_id: trabajoId, tipo: 'tomado_por_fde', texto: 'Tomado', creado: new Date().toISOString() });
      return { ...t };
    },
    async renombrarTrabajo(trabajoId, titulo) {
      const t = trabajos.find((x) => x.id === trabajoId)!;
      t.titulo = titulo;
      return { ...t };
    },
    async aceptarPropuestaEmpresario() { throw new Error('no usado'); },
    async listarEventos(trabajoId) { return eventos.filter((e) => e.trabajo_id === trabajoId); },
    async crearEvento(trabajoId, tipo, texto) {
      const ev: EventoTrabajoDb = { id: `ev-${eventos.length + 1}`, trabajo_id: trabajoId, tipo, texto, creado: new Date().toISOString() };
      eventos.push(ev);
      return ev;
    },
    async subirAudio() { throw new Error('no usado'); },
    async borrarAudio() {},
    async listarAvisos() { return [...avisos]; },
    async resolverAviso(avisoId) {
      const a = avisos.find((x) => x.id === avisoId)!;
      a.resuelto = true;
      return { ...a };
    },
    suscribirAvisos(_u, cb, estado) { onAviso = cb; onEstado = estado; return () => { onAviso = null; onEstado = undefined; }; },
    async listarDispositivos() { return [...dispositivos]; },
    async desvincularDispositivo(id) {
      const idx = dispositivos.findIndex((d) => d.id === id);
      if (idx !== -1) dispositivos.splice(idx, 1);
    },
    async crearLanzamiento(trabajoId, fdeId, objetivo, origen) {
      return {
        id: 'lanz-1',
        trabajo_id: trabajoId,
        fde_id: fdeId,
        origen,
        objetivo,
        estado: 'pendiente',
        run_id: null,
        resultado: {},
        error: null,
        creado: new Date().toISOString(),
        actualizado: new Date().toISOString(),
      };
    },
    async obtenerUltimoLanzamiento() { return null; },
  };

  return {
    servicio,
    emitirAviso(a: AvisoDb) {
      avisos.unshift(a);
      onAviso?.(a);
    },
    agregarSinRealtime(a: AvisoDb) { avisos.unshift(a); },
    reconectar() { onEstado?.(true); },
  };
}

describe('estado real del FDE móvil (con doble en memoria)', () => {
  beforeEach(() => {
    reiniciarEstadoFde();
  });

  afterEach(() => {
    reiniciarEstadoFde();
    restablecerServicioMovil();
  });

  test('cargarDatosFde, aceptarTrabajoFdeActual, crearTrabajoDesdeHojaFde e instrucciones', async () => {
    const doble = crearDobleFde();
    configurarServicioMovil(doble.servicio);

    await cargarDatosFde('fde-1');
    expect(fde.trabajos.length).toBe(1);
    expect(fde.dispositivos.length).toBe(1);

    const aceptado = await aceptarTrabajoFdeActual('t-abierto', 'fde-1');
    expect(aceptado?.fde_id).toBe('fde-1');
    expect(aceptado?.estado).toBe('revision');

    const creado = await crearTrabajoDesdeHojaFde('fde-1', 'Clínica Norte', 'Citas');
    expect(creado?.titulo).toBe('Clínica Norte · Citas');

    const ev = await enviarInstruccionFde('t-abierto', 'Revisar flujo de caja', 'voz');
    expect(ev?.tipo).toBe('instruccion_voz');

    expect(await desvincularDispositivoFde('d-1')).toBe(true);
    expect(fde.dispositivos.length).toBe(0);
  });

  test('avisos Realtime llegan al banner y se resuelven', async () => {
    const doble = crearDobleFde();
    configurarServicioMovil(doble.servicio);
    await cargarDatosFde('fde-1');

    doble.emitirAviso({
      id: 'av-fde-1',
      destinatario_id: 'fde-1',
      trabajo_id: 't-abierto',
      tipo: 'reparaciones',
      titulo: 'Se agotaron las 3 reparaciones',
      detalle: 'Requiere tu decisión.',
      resuelto: false,
      creado: new Date().toISOString(),
    });

    expect(fde.bannerAviso?.id).toBe('av-fde-1');
    await resolverAvisoFde('av-fde-1');
    expect(fde.avisos[0].resuelto).toBe(true);
    expect(fde.bannerAviso).toBeNull();
  });

  test('al reconectar recupera avisos recibidos sin Realtime', async () => {
    const doble = crearDobleFde();
    configurarServicioMovil(doble.servicio);
    await cargarDatosFde('fde-1');
    doble.agregarSinRealtime({
      id: 'av-perdido', destinatario_id: 'fde-1', trabajo_id: null,
      tipo: 'aprobacion', titulo: 'Quimera: necesita tu decisión',
      detalle: 'Un objetivo espera tu decisión.', resuelto: false,
      creado: new Date().toISOString(),
    });
    doble.reconectar();
    await new Promise((resolver) => setTimeout(resolver, 0));
    expect(fde.avisos.map((a) => a.id)).toContain('av-perdido');
  });

  test('crearLanzamientoFde crea lanzamiento pendiente y lo refleja en fde.ultimoLanzamiento', async () => {
    const doble = crearDobleFde();
    configurarServicioMovil(doble.servicio);
    await cargarDatosFde('fde-1');

    const creado = await crearLanzamientoFde('t-abierto', 'fde-1', 'Automatizar cierres diarios', 'trabajo');
    expect(creado?.estado).toBe('pendiente');
    expect(creado?.origen).toBe('trabajo');
    expect(fde.ultimoLanzamiento?.id).toBe('lanz-1');
  });

  test('el detalle distingue carga de vacío y evita mostrar eventos de otro trabajo', async () => {
    const doble = crearDobleFde();
    let entregarPrimero: ((eventos: EventoTrabajoDb[]) => void) | undefined;
    doble.servicio.listarEventos = (id) => id === 'primero'
      ? new Promise<EventoTrabajoDb[]>((resolver) => { entregarPrimero = resolver; })
      : Promise.resolve([]);
    configurarServicioMovil(doble.servicio);

    const primero = abrirTrabajoFde('primero');
    expect(fde.cargandoDetalle).toBe(true);
    const segundo = abrirTrabajoFde('segundo');
    await segundo;
    expect(fde.cargandoDetalle).toBe(false);
    expect(fde.eventos).toEqual([]);
    entregarPrimero?.([{ id: 'viejo', trabajo_id: 'primero', tipo: 'nota', texto: 'Anterior', creado: '2026-01-01' }]);
    await primero;
    expect(fde.seleccionadoId).toBe('segundo');
    expect(fde.eventos).toEqual([]);
  });

  test('una carga anterior del mismo trabajo no pisa la más reciente', async () => {
    const doble = crearDobleFde();
    let resolverPrimera: ((eventos: EventoTrabajoDb[]) => void) | undefined;
    let llamadas = 0;
    doble.servicio.listarEventos = () => ++llamadas === 1
      ? new Promise<EventoTrabajoDb[]>((resolver) => { resolverPrimera = resolver; })
      : Promise.resolve([{ id: 'nuevo', trabajo_id: 't-abierto', tipo: 'nota', texto: 'Actual', creado: '2026-01-02' }]);
    configurarServicioMovil(doble.servicio);
    const anterior = abrirTrabajoFde('t-abierto');
    await abrirTrabajoFde('t-abierto');
    resolverPrimera?.([{ id: 'viejo', trabajo_id: 't-abierto', tipo: 'nota', texto: 'Anterior', creado: '2026-01-01' }]);
    await anterior;
    expect(fde.eventos.map((evento) => evento.id)).toEqual(['nuevo']);
  });

  test('una carga pendiente no restaura datos tras salir de la sesión', async () => {
    const doble = crearDobleFde();
    let resolver: ((trabajos: TrabajoDb[]) => void) | undefined;
    doble.servicio.listarTrabajos = () => new Promise<TrabajoDb[]>((res) => { resolver = res; });
    configurarServicioMovil(doble.servicio);
    const carga = cargarDatosFde('fde-1');
    reiniciarEstadoFde();
    resolver?.([{ id: 'privado' } as TrabajoDb]);
    await carga;
    expect(fde.trabajos).toEqual([]);
    expect(fde.cargando).toBe(false);
  });

  test('cambiar de usuario borra datos previos antes de esperar la nueva carga', async () => {
    const doble = crearDobleFde();
    configurarServicioMovil(doble.servicio);
    await cargarDatosFde('fde-1');
    expect(fde.trabajos.length).toBe(1);
    let resolver: ((trabajos: TrabajoDb[]) => void) | undefined;
    doble.servicio.listarTrabajos = () => new Promise((res) => { resolver = res; });

    const carga = cargarDatosFde('fde-2');
    expect(fde.trabajos).toEqual([]);
    expect(fde.dispositivos).toEqual([]);
    resolver?.([]);
    await carga;
    expect(fde.trabajos).toEqual([]);
    expect(fde.cargando).toBe(false);
  });

  test('un trabajo creado durante el cierre de sesión no restaura datos privados', async () => {
    const doble = crearDobleFde();
    let resolver: ((trabajo: TrabajoDb) => void) | undefined;
    doble.servicio.crearTrabajoFde = () => new Promise<TrabajoDb>((res) => { resolver = res; });
    configurarServicioMovil(doble.servicio);
    const pendiente = crearTrabajoDesdeHojaFde('fde-1', 'Clínica Norte', 'Citas');
    reiniciarEstadoFde();
    resolver?.({ id: 'nuevo' } as TrabajoDb);
    await pendiente;
    expect(fde.trabajos).toEqual([]);
    expect(fde.seleccionadoId).toBeNull();
    expect(fde.eventos).toEqual([]);
  });

  test('una falla al consultar eventos no convierte un trabajo creado en fallo de creación', async () => {
    const doble = crearDobleFde();
    doble.servicio.listarEventos = async () => { throw new Error('Sin acceso a eventos'); };
    configurarServicioMovil(doble.servicio);
    const creado = await crearTrabajoDesdeHojaFde('fde-1', 'Clínica Norte', 'Citas');
    expect(creado?.id).toBe('t-2');
    expect(fde.trabajos.map((trabajo) => trabajo.id)).toEqual(['t-2']);
    expect(fde.error).toContain('Trabajo creado');
  });

  test('eventos tardíos del trabajo creado no reemplazan el detalle abierto después', async () => {
    const doble = crearDobleFde();
    let resolver: ((eventos: EventoTrabajoDb[]) => void) | undefined;
    doble.servicio.listarEventos = (id) => id === 't-2'
      ? new Promise((res) => { resolver = res; })
      : Promise.resolve([]);
    configurarServicioMovil(doble.servicio);

    const creacion = crearTrabajoDesdeHojaFde('fde-1', 'Clínica Norte', 'Citas');
    await Promise.resolve();
    await abrirTrabajoFde('t-abierto');
    resolver?.([{ id: 'tardio', trabajo_id: 't-2', tipo: 'nota', texto: 'Viejo', creado: '2026-01-01' }]);
    await creacion;
    expect(fde.seleccionadoId).toBe('t-abierto');
    expect(fde.eventos).toEqual([]);
  });

  test('una falla de carga se muestra como error y termina el estado de espera', async () => {
    const doble = crearDobleFde();
    doble.servicio.listarDispositivos = async () => { throw new Error('Sin acceso a dispositivos'); };
    configurarServicioMovil(doble.servicio);
    await cargarDatosFde('fde-1');
    expect(fde.cargando).toBe(false);
    expect(fde.error).toBe('Sin acceso a dispositivos');

    doble.servicio.listarEventos = async () => { throw new Error('Sin acceso a eventos'); };
    await abrirTrabajoFde('t-abierto');
    expect(fde.cargandoDetalle).toBe(false);
    expect(fde.error).toBe('Sin acceso a eventos');
    expect(fde.eventos).toEqual([]);
  });
});

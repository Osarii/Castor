import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicioMovil, restablecerServicioMovil } from '../datos/servicio';
import type { AvisoDb, EventoTrabajoDb, ServicioMovil, TrabajoDb } from '../datos/tipos';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  aceptarPropuestaEmpresario,
  actualizarResumenEditable,
  borrarAudioEmpresario,
  cargarDatosEmpresario,
  empresario,
  enviarProblemaEmpresario,
  iniciarResumenContar,
  irAntesDeEnviar,
  mostrarResumenEditable,
  reiniciarEstadoEmpresario,
  resolverAvisoEmpresario,
  subirArchivoAudioEmpresario,
} = await import('./empresario.svelte');

function crearDobleEmpresario() {
  const trabajos: TrabajoDb[] = [];
  const eventos: EventoTrabajoDb[] = [];
  const avisos: AvisoDb[] = [];
  const audiosBorrados: string[] = [];
  let onAvisoRealtime: ((a: AvisoDb) => void) | null = null;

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
    async crearTrabajoEmpresario(userId, titulo, resumen) {
      const t: TrabajoDb = {
        id: `t-${trabajos.length + 1}`,
        empresario_id: userId,
        fde_id: null,
        titulo,
        resumen,
        estado: 'recibido',
        reparaciones: 0,
        creado: new Date().toISOString(),
        actualizado: new Date().toISOString(),
      };
      trabajos.unshift(t);
      eventos.push({ id: `ev-${eventos.length + 1}`, trabajo_id: t.id, tipo: 'recibido', texto: resumen, creado: t.creado });
      return t;
    },
    async crearTrabajoFde() { throw new Error('no usado'); },
    async aceptarTrabajoFde() { throw new Error('no usado'); },
    async renombrarTrabajo() { throw new Error('no usado'); },
    async aceptarPropuestaEmpresario(trabajoId) {
      const t = trabajos.find((x) => x.id === trabajoId)!;
      t.estado = 'aceptado';
      eventos.push({ id: `ev-${eventos.length + 1}`, trabajo_id: t.id, tipo: 'propuesta_aceptada', texto: 'Propuesta aceptada', creado: new Date().toISOString() });
      return { ...t };
    },
    async listarEventos(trabajoId) { return eventos.filter((e) => e.trabajo_id === trabajoId); },
    async crearEvento(trabajoId, tipo, texto) {
      const ev: EventoTrabajoDb = { id: `ev-${eventos.length + 1}`, trabajo_id: trabajoId, tipo, texto, creado: new Date().toISOString() };
      eventos.push(ev);
      return ev;
    },
    async subirAudio(userId, _archivo, nombre) {
      return { ruta: `${userId}/123-${nombre}`, nombre };
    },
    async borrarAudio(ruta) {
      audiosBorrados.push(ruta);
    },
    async listarAvisos() { return [...avisos]; },
    async resolverAviso(avisoId) {
      const a = avisos.find((x) => x.id === avisoId)!;
      a.resuelto = true;
      return { ...a };
    },
    suscribirAvisos(_userId, cb) {
      onAvisoRealtime = cb;
      return () => { onAvisoRealtime = null; };
    },
    async listarDispositivos() { return []; },
    async desvincularDispositivo() {},
    async crearLanzamiento() { throw new Error('no usado'); },
    async obtenerUltimoLanzamiento() { return null; },
  };

  return {
    servicio,
    audiosBorrados,
    emitirAviso(a: AvisoDb) {
      avisos.unshift(a);
      onAvisoRealtime?.(a);
    },
  };
}

describe('flujo real del empresario (con doble en memoria)', () => {
  beforeEach(() => {
    reiniciarEstadoEmpresario();
  });

  afterEach(() => {
    reiniciarEstadoEmpresario();
    restablecerServicioMovil();
  });

  test('subir audio, borrarlo de Storage, armar resumen y enviar crea trabajo y evento', async () => {
    const doble = crearDobleEmpresario();
    configurarServicioMovil(doble.servicio);

    const subido = await subirArchivoAudioEmpresario('emp-1', new Blob(['audio']), 'nota.webm');
    expect(subido?.ruta).toBe('emp-1/123-nota.webm');

    empresario.respuestas.quitaTiempo = 'Cuadrar ventas e inventario cada semana';
    expect(iniciarResumenContar()).toBe(true);
    mostrarResumenEditable();
    actualizarResumenEditable('Necesito descontar inventario al cobrar cada venta.');
    irAntesDeEnviar();

    expect(await borrarAudioEmpresario()).toBe(true);
    expect(doble.audiosBorrados).toEqual(['emp-1/123-nota.webm']);
    expect(empresario.audioSubido).toBeNull();
    expect(empresario.audioBorrado).toBe(true);

    const creado = await enviarProblemaEmpresario('emp-1');
    expect(creado?.estado).toBe('recibido');
    expect(empresario.pasoContar).toBe('enviado');
    expect(empresario.trabajos.length).toBe(1);
    expect(empresario.eventos.length).toBe(1);

    const aceptado = await aceptarPropuestaEmpresario(creado!.id);
    expect(aceptado?.estado).toBe('aceptado');
    expect(empresario.eventos.length).toBe(2);
  });

  test('suscripción Realtime agrega aviso nuevo al banner y permite resolverlo', async () => {
    const doble = crearDobleEmpresario();
    configurarServicioMovil(doble.servicio);
    await cargarDatosEmpresario('emp-1');

    doble.emitirAviso({
      id: 'av-1',
      destinatario_id: 'emp-1',
      trabajo_id: null,
      tipo: 'propuesta',
      titulo: 'Tu propuesta está lista',
      detalle: 'Revísala cuando gustes.',
      resuelto: false,
      creado: new Date().toISOString(),
    });

    expect(empresario.avisos.length).toBe(1);
    expect(empresario.bannerAviso?.id).toBe('av-1');

    await resolverAvisoEmpresario('av-1');
    expect(empresario.avisos[0].resuelto).toBe(true);
    expect(empresario.bannerAviso).toBeNull();
  });
});

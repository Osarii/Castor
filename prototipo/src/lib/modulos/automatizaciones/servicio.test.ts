import { describe, expect, test } from 'bun:test';
import { crearServicio } from './servicio';

function entorno() {
  let raw: string | null = null, ahora = 1000, falloGuardar = false, falloMotor = false;
  let llamadas = 0, avisos = 0, id = 0, cola = Promise.resolve();
  const timers = new Map<number, { f: () => void; ms: number }>();
  let timerId = 0;
  const d = {
    leer: () => raw,
    guardar: (v: string) => { if (falloGuardar) throw new Error('Disco lleno'); raw = v; },
    exclusivo: async <T>(f: () => Promise<T>): Promise<T> => {
      const anterior = cola; let liberar!: () => void;
      cola = new Promise<void>(r => liberar = r);
      await anterior; try { return await f(); } finally { liberar(); }
    },
    ahora: () => ahora, id: () => `a${++id}`,
    continuar: async (_origen: string, solicitud: string) => { llamadas++; const e = JSON.parse(raw!)[0].historial[0]; expect(e.estado).toBe('enviada'); expect(e.objetivoEjecucion).toBe(solicitud); if (falloMotor) throw new Error('Sin cuota'); return 'Objetivo pausado por horario'; },
    avisar: () => { avisos++; expect(JSON.parse(raw!)[0].historial.length).toBeGreaterThan(0); },
    programar: (f: () => void, ms: number) => { const id = ++timerId; timers.set(id, { f, ms }); return id as unknown as ReturnType<typeof setTimeout>; },
    cancelar: (id: ReturnType<typeof setTimeout>) => { timers.delete(id as unknown as number); },
  };
  return { d, timers, get raw() { return raw; }, set raw(v) { raw = v; },
    set ahora(v: number) { ahora = v; }, set falloGuardar(v: boolean) { falloGuardar = v; }, set falloMotor(v: boolean) { falloMotor = v; },
    get llamadas() { return llamadas; }, get avisos() { return avisos; }, crear: () => crearServicio(d) };
}

describe('servicio local de automatizaciones', () => {
  test('solo un temporizador; detener, pausar y reanudar sin sondeo', async () => {
    const e = entorno(), s = e.crear(); const detener = s.iniciar();
    await s.crear('Revisar', null, 'diaria', 2000);
    await s.crear('Otro', null, 'semanal', 3000);
    expect(e.timers.size).toBe(1);
    expect([...e.timers.values()][0].ms).toBe(1000);
    await s.pausar('a1'); expect([...e.timers.values()][0].ms).toBe(2000);
    await s.pausar('a2'); expect(e.timers.size).toBe(0);
    e.ahora = 90000000; await s.pausar('a1');
    expect(s.estado.lista[0].proxima).toBeGreaterThan(90000000);
    expect(e.avisos).toBe(0); detener(); expect(e.timers.size).toBe(0);
  });
  test('hora, reapertura y ejecutar ahora no gastan cuota; doble aprobación solo envía una vez', async () => {
    const e = entorno(), s = e.crear();
    await s.crear('Trabajo', 'objetivo', 'diaria', 2000);
    e.ahora = 100000000; await s.revisar();
    const nueva = e.crear(); await nueva.revisar(); await nueva.ahora('a1');
    expect(e.avisos).toBe(1); expect(e.llamadas).toBe(0);
    const id = nueva.estado.lista[0].historial[0].id;
    const resultados = await Promise.allSettled([s.aprobar('a1', id), nueva.aprobar('a1', id)]);
    expect(resultados.filter(r => r.status === 'fulfilled')).toHaveLength(1);
    expect(e.llamadas).toBe(1);
    expect(JSON.parse(e.raw!)[0].historial[0].estado).toBe('aceptada');
  });
  test('sin escritura durable no hay aviso ni invocación', async () => {
    const e = entorno(), s = e.crear(); await s.crear('Trabajo', 'o', 'una', 2000);
    e.ahora = 2000; e.falloGuardar = true; await s.revisar();
    expect(e.avisos).toBe(0); expect(e.llamadas).toBe(0);
    e.falloGuardar = false; await s.revisar();
    e.falloGuardar = true;
    await expect(s.aprobar('a1', s.estado.lista[0].historial[0].id)).rejects.toThrow();
    expect(e.llamadas).toBe(0);
  });
  test('envío interrumpido al cerrar no se reintenta al abrir', async () => {
    const e = entorno(), s = e.crear(); await s.crear('Trabajo', 'o', 'diaria', 2000);
    e.ahora = 2000; await s.revisar();
    const datos = JSON.parse(e.raw!); datos[0].historial[0].estado = 'enviada'; e.raw = JSON.stringify(datos);
    const nueva = e.crear(); e.ahora = 999999999; await nueva.revisar(); await nueva.ahora('a1');
    await expect(nueva.aprobar('a1', datos[0].historial[0].id)).rejects.toThrow();
    expect(e.llamadas).toBe(0); expect(nueva.estado.lista[0].historial).toHaveLength(1);
    await nueva.cerrarSolicitud('a1', datos[0].historial[0].id); await nueva.ahora('a1');
    expect(nueva.estado.lista[0].historial[0].estado).toBe('pendiente');
  });
  test('error del motor queda en historial y nunca se reintenta solo; borrar no toca el motor', async () => {
    const e = entorno(), s = e.crear(); await s.crear('Trabajo', 'o', 'una', 2000);
    e.ahora = 2000; await s.revisar(); e.falloMotor = true;
    await s.aprobar('a1', s.estado.lista[0].historial[0].id);
    expect(s.estado.lista[0].historial[0].estado).toBe('error');
    await s.revisar(); expect(e.llamadas).toBe(1);
    await s.borrar('a1'); expect(s.estado.lista).toEqual([]); expect(e.llamadas).toBe(1);
  });
  test('almacén corrupto se conserva y frena las mutaciones', async () => {
    const e = entorno(), s = e.crear(); e.raw = '{'; await s.revisar();
    expect(s.estado.error).toBeTruthy();
    await expect(s.crear('Trabajo', null, 'una', 2000)).rejects.toThrow();
    expect(e.raw).toBe('{'); expect(e.timers.size).toBe(0);
  });
  test('atrasar el reloj y reanudar no repite una ocurrencia consumida', async () => {
    const e = entorno(), s = e.crear(); await s.crear('Aviso', null, 'diaria', 2000);
    e.ahora = 2000; await s.revisar();
    const proxima = s.estado.lista[0].proxima;
    await s.pausar('a1'); e.ahora = 1000; await s.pausar('a1');
    expect(s.estado.lista[0].proxima).toBe(proxima);
    e.ahora = 2000; await s.revisar(); expect(e.avisos).toBe(1);
  });
  test('sin automatizaciones no hay temporizador; próxima muy lejana respeta el límite del sistema', async () => {
    const e = entorno(), s = e.crear(); s.iniciar(); await s.revisar(); expect(e.timers.size).toBe(0);
    await s.crear('Futuro', null, 'una', 4000000000);
    expect([...e.timers.values()][0].ms).toBe(2147483647);
  });
  test('dos fechas aprobadas tienen objetivos independientes; nunca se reutiliza el de la primera', async () => {
    const e = entorno(), s = e.crear(); await s.crear('Trabajo', 'o', 'diaria', 2000);
    e.ahora = 2000; await s.revisar(); await s.aprobar('a1', s.estado.lista[0].historial[0].id);
    const primera = s.estado.lista[0].historial[0].objetivoEjecucion;
    e.ahora = 86402000; await s.revisar(); expect(e.llamadas).toBe(1);
    await s.aprobar('a1', s.estado.lista[0].historial[0].id);
    expect(e.llamadas).toBe(2); expect(s.estado.lista[0].historial[0].objetivoEjecucion).not.toBe(primera);
  });
});

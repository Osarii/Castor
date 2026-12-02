import { describe, expect, test } from 'bun:test';
import {
  procesarSiguienteLanzamiento,
  iniciarCicloPuente,
  type IRepositorioPuente,
  type LanzamientoPuente,
} from './ciclo';
import type { EventoFiber, IClienteFiber } from './fiber';

function crearRepoEnMemoria(inicial: LanzamientoPuente[]) {
  const filas = new Map<string, LanzamientoPuente>(inicial.map((f) => [f.id, { ...f }]));
  const eventos: { trabajoId: string; tipo: string; texto: string }[] = [];

  const repo: IRepositorioPuente = {
    async buscarPendiente() {
      for (const f of filas.values()) {
        if (f.estado === 'pendiente') return { ...f };
      }
      return null;
    },
    async tomarAtomicamente(id: string) {
      const f = filas.get(id);
      if (!f || f.estado !== 'pendiente') return null;
      f.estado = 'tomado';
      return { ...f };
    },
    async actualizarLanzamiento(id, cambios) {
      const f = filas.get(id);
      if (!f) throw new Error('Fila inexistente');
      Object.assign(f, cambios);
    },
    async registrarEvento(trabajoId, tipo, texto) {
      eventos.push({ trabajoId, tipo, texto });
    },
  };

  return { repo, filas, eventos };
}

function crearFiberSimulado(modo: 'exito' | 'fallo' | 'caido'): IClienteFiber {
  return {
    async bootstrap() {
      if (modo === 'caido') throw new Error('ECONNREFUSED 127.0.0.1:4327');
      return { csrf: 'csrf-demo', paired: true };
    },
    async abrirSesion() {
      return 'ses-1';
    },
    async crearProyecto(nombre) {
      return {
        id: `proj-${nombre}`,
        repo_root: '/tmp/proj/repo',
        head: 'deadbeef1234',
      };
    },
    async iniciarMision(_sessionId, projectId) {
      return { run_id: 'run-12345678', status: 'RUNNING', project_id: projectId };
    },
    async escucharEventos(_runId, alEvento) {
      const lista: EventoFiber[] =
        modo === 'exito'
          ? [
              { type: 'phase', phase: 'supervisor', status: 'RUNNING' },
              {
                type: 'finished',
                status: 'VERIFIED',
                result: { changed_files: ['src/demo-nucleo.js'], audit: { verdict: 'PASS' } },
              },
            ]
          : [
              {
                type: 'finished',
                status: 'FAILED',
                error: 'Fallo en pruebas aisladas',
              },
            ];
      let ultimo: EventoFiber | null = null;
      for (const ev of lista) {
        ultimo = ev;
        await alEvento(ev);
      }
      return ultimo;
    },
    leerEvidencia() {
      return modo === 'exito' ? { status: 'VERIFIED', audit_verdict: 'PASS', run_id: 'run-12345678' } : null;
    },
  };
}

function filaBase(id = 'lanz-1'): LanzamientoPuente {
  return {
    id,
    trabajo_id: 'trab-1',
    fde_id: 'fde-1',
    origen: 'trabajo',
    objetivo: 'Implementar módulo de cierres diarios.',
    estado: 'pendiente',
    run_id: null,
    resultado: {},
    error: null,
  };
}

test('detener espera la actualización en vuelo y no toma otro lanzamiento', async () => {
  const { repo, filas } = crearRepoEnMemoria([filaBase(), filaBase('lanz-2')]);
  const fiber = crearFiberSimulado('exito');
  const escuchar = fiber.escucharEventos;
  let liberar!: () => void;
  let notificarInicio!: () => void;
  const bloqueo = new Promise<void>((resolve) => { liberar = resolve; });
  const inicio = new Promise<void>((resolve) => { notificarInicio = resolve; });
  fiber.escucharEventos = async (...args) => {
    notificarInicio();
    await bloqueo;
    return escuchar(...args);
  };
  const ciclo = iniciarCicloPuente({ repo, fiber, intervaloMs: 1 });
  await inicio;
  let detenido = false;
  const parada = ciclo.detener().then(() => { detenido = true; });
  await Bun.sleep(10);
  expect(detenido).toBe(false);
  expect(filas.get('lanz-1')?.estado).toBe('en_curso');
  liberar();
  await parada;
  expect(filas.get('lanz-1')?.estado).toBe('verificado');
  expect(filas.get('lanz-2')?.estado).toBe('pendiente');
});

for (const status of ['FAILED', 'CANCELLED']) {
  test(`${status} prevalece sobre una evidencia PASS`, async () => {
    const { repo, filas } = crearRepoEnMemoria([filaBase()]);
    const fiber = crearFiberSimulado('exito');
    fiber.escucharEventos = async () => ({ status });
    await procesarSiguienteLanzamiento({ repo, fiber });
    expect(filas.get('lanz-1')?.estado).toBe(status === 'CANCELLED' ? 'cancelado' : 'fallido');
  });
}

test('lee audit_verdict de la evidencia verificada', async () => {
  const { repo, filas } = crearRepoEnMemoria([filaBase()]);
  const fiber = crearFiberSimulado('exito');
  fiber.escucharEventos = async () => null;
  await procesarSiguienteLanzamiento({ repo, fiber });
  expect(filas.get('lanz-1')?.estado).toBe('verificado');
});

describe('puente/ciclo', () => {
  test('toma atómica: dos invocaciones concurrentes solo procesan la fila una vez', async () => {
    const { repo, filas } = crearRepoEnMemoria([filaBase()]);
    const fiber = crearFiberSimulado('exito');

    const [r1, r2] = await Promise.all([
      procesarSiguienteLanzamiento({ repo, fiber }),
      procesarSiguienteLanzamiento({ repo, fiber }),
    ]);

    expect([r1, r2].filter(Boolean)).toHaveLength(1);
    expect(filas.get('lanz-1')?.estado).toBe('verificado');
  });

  test('flujo exitoso actualiza a verificado, guarda resultado y registra eventos', async () => {
    const { repo, filas, eventos } = crearRepoEnMemoria([filaBase()]);
    const ok = await procesarSiguienteLanzamiento({
      repo,
      fiber: crearFiberSimulado('exito'),
    });

    expect(ok).toBe(true);
    const fila = filas.get('lanz-1')!;
    expect(fila.estado).toBe('verificado');
    expect(fila.run_id).toBe('run-12345678');
    expect(fila.error).toBeNull();
    expect(fila.resultado.evidencia).toEqual({ status: 'VERIFIED', audit_verdict: 'PASS', run_id: 'run-12345678' });
    expect(eventos.some((e) => e.tipo === 'lanzamiento_verificado')).toBe(true);
  });

  test('flujo fallido marca la fila como fallido con detalle de error', async () => {
    const { repo, filas, eventos } = crearRepoEnMemoria([filaBase()]);
    await procesarSiguienteLanzamiento({
      repo,
      fiber: crearFiberSimulado('fallo'),
    });

    const fila = filas.get('lanz-1')!;
    expect(fila.estado).toBe('fallido');
    expect(fila.error).toContain('Fallo en pruebas aisladas');
    expect(eventos.some((e) => e.tipo === 'lanzamiento_fallido')).toBe(true);
  });

  test('cuando Fiber está caído marca fallido y no deja la fila colgada en tomado', async () => {
    const { repo, filas, eventos } = crearRepoEnMemoria([filaBase()]);
    await procesarSiguienteLanzamiento({
      repo,
      fiber: crearFiberSimulado('caido'),
    });

    const fila = filas.get('lanz-1')!;
    expect(fila.estado).toBe('fallido');
    expect(fila.error).toContain('ECONNREFUSED');
    expect(eventos.some((e) => e.tipo === 'lanzamiento_fallido')).toBe(true);
  });
});

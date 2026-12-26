import { describe, expect, it } from 'bun:test';
import { crearPresenciaMovil, type FilaEquipoMovil } from './presenciaMovil';

function preparar(overrides: Partial<Parameters<typeof crearPresenciaMovil>[0]> = {}) {
  let tiempo = 1_000_000;
  let direccion: string | null = '100.100.1.2';
  let accesoGithub = true;
  let equipo = 'Mac de Jared';
  const configuraciones: Array<{ usuarioId: string; supabaseUrl: string; supabaseAnonKey: string } | null> = [];
  const guardados: FilaEquipoMovil[] = [];
  const borrados: Array<{ usuarioId: string; equipoId: string }> = [];
  let timersCreados = 0;
  let timersCancelados = 0;
  let ultimoIntervaloMs = 0;

  const presencia = crearPresenciaMovil({
    esEscritorio: () => true,
    esPruebaUi: () => false,
    supabaseUrl: () => 'https://ejemplo.supabase.co',
    supabaseAnonKey: () => 'anon-key',
    equipoId: () => 'equipo-mac-1234',
    nombreEquipo: () => 'Mac de respaldo',
    estadoPuerta: async () => ({ direccion, acceso_github: accesoGithub, equipo }),
    configurarCuenta: async (s) => { configuraciones.push(s); },
    guardarEquipo: async (f) => { guardados.push(f); },
    borrarEquipo: async (usuarioId, equipoId) => { borrados.push({ usuarioId, equipoId }); },
    ahora: () => tiempo,
    programar: (_fn, ms) => { ultimoIntervaloMs = ms; timersCreados++; return timersCreados as unknown as ReturnType<typeof setInterval>; },
    cancelar: () => { timersCancelados++; },
    ...overrides,
  });

  return {
    presencia,
    configuraciones,
    guardados,
    borrados,
    setTiempo: (t: number) => { tiempo = t; },
    setDireccion: (d: string | null) => { direccion = d; },
    setAccesoGithub: (a: boolean) => { accesoGithub = a; },
    setEquipo: (e: string) => { equipo = e; },
    get timersCreados() { return timersCreados; },
    get timersCancelados() { return timersCancelados; },
    get ultimoIntervaloMs() { return ultimoIntervaloMs; },
  };
}

describe('presenciaMovil', () => {
  it('anuncia al iniciar sesión con Tailscale, acceso encendido y usa el nombre del equipo', async () => {
    const h = preparar();
    await h.presencia.sincronizar('user-1');
    expect(h.configuraciones).toHaveLength(1);
    expect(h.configuraciones[0]?.usuarioId).toBe('user-1');
    expect(h.guardados).toHaveLength(1);
    expect(h.guardados[0]).toMatchObject({
      usuario_id: 'user-1',
      equipo_id: 'equipo-mac-1234',
      nombre: 'Mac de Jared',
      direccion: '100.100.1.2:8790',
    });
  });

  it('no anuncia sin sesión, sin Tailscale o con acceso apagado', async () => {
    const h1 = preparar();
    await h1.presencia.sincronizar(null);
    expect(h1.guardados).toHaveLength(0);

    const h2 = preparar();
    h2.setDireccion(null);
    await h2.presencia.sincronizar('user-1');
    expect(h2.configuraciones).toHaveLength(1);
    expect(h2.guardados).toHaveLength(0);

    const h3 = preparar();
    h3.setAccesoGithub(false);
    await h3.presencia.sincronizar('user-1');
    expect(h3.guardados).toHaveLength(0);
    expect(h3.configuraciones.at(-1)).toBeNull();
  });

  it('revisa cada minuto, actualiza si cambia la dirección y no antes de 10 minutos si no cambia', async () => {
    const h = preparar();
    await h.presencia.sincronizar('user-1');
    expect(h.ultimoIntervaloMs).toBe(60 * 1000);
    expect(h.guardados).toHaveLength(1);

    h.setTiempo(1_000_000 + 60 * 1000);
    await h.presencia.tick();
    expect(h.guardados).toHaveLength(1);

    h.setDireccion('100.100.1.9');
    await h.presencia.tick();
    expect(h.guardados).toHaveLength(2);
    expect(h.guardados[1].direccion).toBe('100.100.1.9:8790');

    h.setTiempo(1_000_000 + 11 * 60 * 1000 + 1);
    await h.presencia.tick();
    expect(h.guardados).toHaveLength(3);
  });

  it('borra al cerrar sesión y al apagar el acceso', async () => {
    const h = preparar();
    await h.presencia.sincronizar('user-1');
    await h.presencia.limpiarAntesDeSalir();
    expect(h.borrados).toEqual([{ usuarioId: 'user-1', equipoId: 'equipo-mac-1234' }]);
    expect(h.configuraciones.at(-1)).toBeNull();

    await h.presencia.sincronizar('user-1');
    await h.presencia.alCambiarAcceso(false);
    expect(h.borrados).toHaveLength(2);
  });

  it('apagar y volver a encender vuelve a anunciar al mismo usuario', async () => {
    const h = preparar();
    await h.presencia.sincronizar('user-1');
    expect(h.guardados).toHaveLength(1);

    h.setAccesoGithub(false);
    await h.presencia.alCambiarAcceso(false);
    expect(h.configuraciones.at(-1)).toBeNull();
    expect(h.borrados).toHaveLength(1);

    h.setAccesoGithub(true);
    await h.presencia.alCambiarAcceso(true);
    expect(h.guardados).toHaveLength(2);
    expect(h.configuraciones.at(-1)?.usuarioId).toBe('user-1');
  });

  it('cierre de sesión mientras estadoPuerta está pendiente no deja sesión en la puerta ni fila', async () => {
    let resolverEstado!: (v: { direccion: string | null; acceso_github: boolean; equipo?: string }) => void;
    let avisarInicio!: () => void;
    const estadoIniciado = new Promise<void>((resolve) => { avisarInicio = resolve; });
    const h = preparar({
      estadoPuerta: () => new Promise((resolve) => {
        resolverEstado = resolve;
        avisarInicio();
      }),
    });
    const pSync = h.presencia.sincronizar('user-1');
    await estadoIniciado;
    const pSalir = h.presencia.limpiarAntesDeSalir();
    resolverEstado({ direccion: '100.100.1.2', acceso_github: true, equipo: 'Mac' });
    await Promise.all([pSync, pSalir]);
    expect(h.guardados).toHaveLength(0);
    expect(h.configuraciones.at(-1)).toBeNull();
  });

  it('tres llamadas seguidas a sincronizar escriben una sola fila', async () => {
    const h = preparar();
    await Promise.all([
      h.presencia.sincronizar('user-1'),
      h.presencia.sincronizar('user-1'),
      h.presencia.sincronizar('user-1'),
    ]);
    expect(h.guardados).toHaveLength(1);
  });

  it('error devuelto por guardarEquipo permite reintentar en la siguiente vuelta', async () => {
    let fallar = true;
    const h = preparar({
      guardarEquipo: async (f) => {
        if (fallar) throw new Error('supabase error');
        h.guardados.push(f);
      },
    });
    await h.presencia.sincronizar('user-1');
    expect(h.guardados).toHaveLength(0);

    fallar = false;
    await h.presencia.tick();
    expect(h.guardados).toHaveLength(1);
  });

  it('borrado que nunca responde no bloquea el cierre más de 3 segundos', async () => {
    const h = preparar({
      esperarBorradoMs: 50,
      borrarEquipo: () => new Promise<void>(() => {}),
    });
    await h.presencia.sincronizar('user-1');
    const inicio = Date.now();
    await h.presencia.limpiarAntesDeSalir();
    expect(Date.now() - inicio).toBeLessThan(3000);
    expect(h.configuraciones.at(-1)).toBeNull();
  });

  it('un fallo de red al borrar o tabla inexistente al guardar no rompe el cierre', async () => {
    const h = preparar({
      guardarEquipo: async () => { throw new Error('relation equipos_movil does not exist'); },
      borrarEquipo: async () => { throw new Error('network error'); },
    });
    await expect(h.presencia.sincronizar('user-1')).resolves.toBeUndefined();
    await expect(h.presencia.limpiarAntesDeSalir()).resolves.toBeUndefined();
    expect(h.configuraciones.at(-1)).toBeNull();
  });

  it('limpia al usuario anterior antes de anunciar al nuevo', async () => {
    const h = preparar();
    await h.presencia.sincronizar('user-1');
    await h.presencia.sincronizar('user-2');
    expect(h.borrados[0]).toEqual({ usuarioId: 'user-1', equipoId: 'equipo-mac-1234' });
    expect(h.guardados.at(-1)?.usuario_id).toBe('user-2');
  });

  it('guardado que nunca responde y después salir quita la sesión de inmediato y termina en menos de 3 segundos', async () => {
    let avisarGuardado!: () => void;
    const guardadoIniciado = new Promise<void>((resolve) => { avisarGuardado = resolve; });
    const h = preparar({
      esperarBorradoMs: 50,
      guardarEquipo: () => {
        avisarGuardado();
        return new Promise<void>(() => {});
      },
    });
    void h.presencia.sincronizar('user-1');
    await guardadoIniciado;
    const inicio = Date.now();
    const pSalir = h.presencia.limpiarAntesDeSalir();
    expect(h.configuraciones.at(-1)).toBeNull();
    await pSalir;
    expect(Date.now() - inicio).toBeLessThan(3000);
    expect(h.configuraciones.at(-1)).toBeNull();
  });

  it('configurarCuenta(sesión) lento y salir en medio deja null como última llamada', async () => {
    let resolverCuenta!: () => void;
    let avisarCuenta!: () => void;
    const cuentaIniciada = new Promise<void>((resolve) => { avisarCuenta = resolve; });
    const llamadas: Array<{ usuarioId: string; supabaseUrl: string; supabaseAnonKey: string } | null> = [];
    const h = preparar({
      esperarBorradoMs: 50,
      configurarCuenta: (sesion) => {
        llamadas.push(sesion);
        if (sesion !== null) {
          avisarCuenta();
          return new Promise<void>((resolve) => { resolverCuenta = resolve; });
        }
        return Promise.resolve();
      },
    });
    const pSync = h.presencia.sincronizar('user-1');
    await cuentaIniciada;
    const pSalir = h.presencia.limpiarAntesDeSalir();
    expect(llamadas.at(-1)).toBeNull();
    resolverCuenta();
    await Promise.all([pSync, pSalir]);
    expect(llamadas.at(-1)).toBeNull();
  });

  it('no hace ninguna llamada en prueba_ui o fuera de escritorio', async () => {
    const h1 = preparar({ esPruebaUi: () => true });
    await h1.presencia.sincronizar('user-1');
    await h1.presencia.limpiarAntesDeSalir();
    expect(h1.configuraciones).toHaveLength(0);
    expect(h1.guardados).toHaveLength(0);
    expect(h1.borrados).toHaveLength(0);

    const h2 = preparar({ esEscritorio: () => false });
    await h2.presencia.sincronizar('user-1');
    await h2.presencia.limpiarAntesDeSalir();
    expect(h2.configuraciones).toHaveLength(0);
    expect(h2.guardados).toHaveLength(0);
    expect(h2.borrados).toHaveLength(0);
  });
});

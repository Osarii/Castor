import { supabase } from '$lib/supabase';
import { enTauri } from '$lib/util/tauri';
import { servicioIphone } from './iphone';

const CLAVE_EQUIPO_ID = 'quimera.equipo_movil_id';
const INTERVALO_REVISION_MS = 60 * 1000;
const INTERVALO_ANUNCIO_MS = 10 * 60 * 1000;
const TIMEOUT_BORRADO_MS = 3000;
const PUERTO_MOVIL = 8790;

export interface FilaEquipoMovil {
  usuario_id: string;
  equipo_id: string;
  nombre: string;
  direccion: string;
  actualizado: string;
}

export interface EstadoPuertaPresencia {
  direccion: string | null;
  acceso_github: boolean;
  equipo?: string;
}

export interface DependenciasPresenciaMovil {
  esEscritorio: () => boolean;
  esPruebaUi: () => boolean;
  supabaseUrl: () => string;
  supabaseAnonKey: () => string;
  equipoId: () => string;
  nombreEquipo: () => string;
  estadoPuerta: () => Promise<EstadoPuertaPresencia>;
  configurarCuenta: (sesion: { usuarioId: string; supabaseUrl: string; supabaseAnonKey: string } | null) => Promise<void>;
  guardarEquipo: (fila: FilaEquipoMovil) => Promise<void>;
  borrarEquipo: (usuarioId: string, equipoId: string) => Promise<void>;
  ahora: () => number;
  programar: (fn: () => void, ms: number) => ReturnType<typeof setInterval>;
  cancelar: (id: ReturnType<typeof setInterval>) => void;
  esperarBorradoMs?: number;
}

function obtenerEquipoIdLocal(): string {
  try {
    const existente = localStorage.getItem(CLAVE_EQUIPO_ID);
    if (existente && existente.length >= 8) return existente;
    const nuevo = typeof crypto !== 'undefined' && crypto.randomUUID
      ? crypto.randomUUID()
      : `mac-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
    localStorage.setItem(CLAVE_EQUIPO_ID, nuevo);
    return nuevo;
  } catch {
    return 'mac-quimera-local';
  }
}

function formatearDireccion(direccion: string | null): string | null {
  if (!direccion) return null;
  const limpia = direccion.trim();
  if (!limpia) return null;
  return limpia.includes(':') ? limpia : `${limpia}:${PUERTO_MOVIL}`;
}

function conTimeout<T>(promesa: Promise<T>, ms: number): Promise<T | undefined> {
  return new Promise<T | undefined>((resolve, reject) => {
    const timer = setTimeout(() => resolve(undefined), ms);
    promesa.then(
      (v) => { clearTimeout(timer); resolve(v); },
      (e) => { clearTimeout(timer); reject(e); },
    );
  });
}

export function crearPresenciaMovil(deps: DependenciasPresenciaMovil) {
  let usuarioActivo: string | null = null;
  let ultimaDireccion: string | null = null;
  let ultimoAnuncioMs = 0;
  let temporizador: ReturnType<typeof setInterval> | null = null;
  let version = 0;
  let cola: Promise<void> = Promise.resolve();
  const limiteBorradoMs = deps.esperarBorradoMs ?? TIMEOUT_BORRADO_MS;

  function detenerTemporizador() {
    if (temporizador !== null) {
      deps.cancelar(temporizador);
      temporizador = null;
    }
  }

  function asegurarTemporizador() {
    if (temporizador !== null) return;
    temporizador = deps.programar(() => {
      void tick();
    }, INTERVALO_REVISION_MS);
  }

  function activo(): boolean {
    return deps.esEscritorio() && !deps.esPruebaUi();
  }

  function encolar(fn: () => Promise<void>): Promise<void> {
    const siguiente = cola.then(fn, fn);
    cola = siguiente.then(() => undefined, () => undefined);
    return siguiente;
  }

  async function quitarSesionPuerta() {
    try {
      await deps.configurarCuenta(null);
    } catch {
      // Silencioso.
    }
  }

  async function borrarFila(usuarioId: string | null) {
    if (!usuarioId) return;
    try {
      await conTimeout(deps.borrarEquipo(usuarioId, deps.equipoId()), limiteBorradoMs);
    } catch {
      // Un fallo al borrar (red, tabla inexistente, etc.) no debe impedir cerrar sesión.
    }
  }

  async function limpiarPuertaYFila(usuarioId: string | null, recordarUsuario: boolean) {
    detenerTemporizador();
    if (!recordarUsuario) {
      usuarioActivo = null;
    }
    ultimaDireccion = null;
    ultimoAnuncioMs = 0;
    await quitarSesionPuerta();
    await borrarFila(usuarioId);
  }

  async function anunciarSiCorresponde(usuarioId: string, miVersion: number, forzar = false) {
    if (!activo() || miVersion !== version) return;
    const url = deps.supabaseUrl().trim();
    const key = deps.supabaseAnonKey().trim();
    if (!url || !key) return;

    let estado: EstadoPuertaPresencia;
    try {
      estado = await deps.estadoPuerta();
    } catch {
      return;
    }
    if (miVersion !== version) return;

    if (!estado.acceso_github) {
      await limpiarPuertaYFila(usuarioId, true);
      return;
    }

    try {
      await deps.configurarCuenta({ usuarioId, supabaseUrl: url, supabaseAnonKey: key });
    } catch {
      // Silencioso.
    }
    if (miVersion !== version) {
      await quitarSesionPuerta();
      return;
    }

    const direccion = formatearDireccion(estado.direccion);
    if (!direccion) return;

    const ahora = deps.ahora();
    const cambioDireccion = direccion !== ultimaDireccion;
    const vencioIntervalo = ahora - ultimoAnuncioMs >= INTERVALO_ANUNCIO_MS;
    if (!forzar && !cambioDireccion && !vencioIntervalo) return;

    const nombre = estado.equipo?.trim() || deps.nombreEquipo();
    try {
      await deps.guardarEquipo({
        usuario_id: usuarioId,
        equipo_id: deps.equipoId(),
        nombre,
        direccion,
        actualizado: new Date(ahora).toISOString(),
      });
      if (miVersion !== version) return;
      ultimaDireccion = direccion;
      ultimoAnuncioMs = ahora;
    } catch {
      // Sin conexión, tabla inexistente o error de Supabase: reintenta en la siguiente vuelta.
    }
  }

  function tick(): Promise<void> {
    if (!activo() || !usuarioActivo) return Promise.resolve();
    const miVersion = version;
    const usuario = usuarioActivo;
    return encolar(async () => {
      if (miVersion !== version || !usuarioActivo || usuarioActivo !== usuario) return;
      await anunciarSiCorresponde(usuario, miVersion, false);
    });
  }

  function sincronizar(usuarioId: string | null): Promise<void> {
    if (!activo()) return Promise.resolve();
    if (!usuarioId) {
      version++;
      const anterior = usuarioActivo;
      usuarioActivo = null;
      ultimaDireccion = null;
      ultimoAnuncioMs = 0;
      detenerTemporizador();
      void quitarSesionPuerta();
      return encolar(async () => {
        await borrarFila(anterior);
      });
    }
    const esNuevo = usuarioActivo !== usuarioId;
    if (esNuevo) {
      version++;
    }
    const miVersion = version;
    const anterior = esNuevo ? usuarioActivo : null;
    usuarioActivo = usuarioId;
    if (anterior) {
      ultimaDireccion = null;
      ultimoAnuncioMs = 0;
      void quitarSesionPuerta();
    }
    asegurarTemporizador();
    return encolar(async () => {
      if (miVersion !== version) return;
      if (anterior) {
        await borrarFila(anterior);
        if (miVersion !== version) return;
      }
      await anunciarSiCorresponde(usuarioId, miVersion, false);
    });
  }

  function limpiarAntesDeSalir(): Promise<void> {
    if (!activo()) return Promise.resolve();
    version++;
    const anterior = usuarioActivo;
    usuarioActivo = null;
    ultimaDireccion = null;
    ultimoAnuncioMs = 0;
    detenerTemporizador();
    const limpieza = quitarSesionPuerta();
    const borrado = encolar(async () => {
      await borrarFila(anterior);
    });
    return conTimeout(Promise.all([limpieza, borrado]), limiteBorradoMs).then(() => undefined, () => undefined);
  }

  function alCambiarAcceso(encendido: boolean): Promise<void> {
    if (!activo()) return Promise.resolve();
    version++;
    const miVersion = version;
    if (!encendido) {
      const actual = usuarioActivo;
      ultimaDireccion = null;
      ultimoAnuncioMs = 0;
      detenerTemporizador();
      void quitarSesionPuerta();
      return encolar(async () => {
        await borrarFila(actual);
      });
    }
    if (!usuarioActivo) return Promise.resolve();
    const actual = usuarioActivo;
    asegurarTemporizador();
    return encolar(async () => {
      if (miVersion !== version) return;
      await anunciarSiCorresponde(actual, miVersion, true);
    });
  }

  return {
    sincronizar,
    limpiarAntesDeSalir,
    alCambiarAcceso,
    tick,
    detener: detenerTemporizador,
  };
}

export const presenciaMovil = crearPresenciaMovil({
  esEscritorio: () => enTauri(),
  esPruebaUi: () => typeof window !== 'undefined' && Boolean(window.__QUIMERA_USUARIO_PRUEBA__),
  supabaseUrl: () => import.meta.env.VITE_SUPABASE_URL ?? '',
  supabaseAnonKey: () => import.meta.env.VITE_SUPABASE_ANON_KEY ?? '',
  equipoId: obtenerEquipoIdLocal,
  nombreEquipo: () => (typeof navigator !== 'undefined' && /Mac/i.test(navigator.userAgent) ? 'Mac' : 'Computadora con Quimera'),
  estadoPuerta: () => servicioIphone.estado(),
  configurarCuenta: (sesion) => servicioIphone.configurarCuenta(sesion),
  guardarEquipo: async (fila) => {
    if (!supabase) return;
    const controlador = new AbortController();
    const timer = setTimeout(() => controlador.abort(), TIMEOUT_BORRADO_MS);
    try {
      const { error } = await supabase
        .from('equipos_movil')
        .upsert(fila, { onConflict: 'usuario_id,equipo_id' })
        .abortSignal(controlador.signal);
      if (error) throw error;
    } finally {
      clearTimeout(timer);
    }
  },
  borrarEquipo: async (usuarioId, equipoId) => {
    if (!supabase) return;
    const controlador = new AbortController();
    const timer = setTimeout(() => controlador.abort(), TIMEOUT_BORRADO_MS);
    try {
      const { error } = await supabase
        .from('equipos_movil')
        .delete()
        .eq('usuario_id', usuarioId)
        .eq('equipo_id', equipoId)
        .abortSignal(controlador.signal);
      if (error) throw error;
    } finally {
      clearTimeout(timer);
    }
  },
  ahora: () => Date.now(),
  programar: (fn, ms) => setInterval(fn, ms),
  cancelar: (id) => clearInterval(id),
});

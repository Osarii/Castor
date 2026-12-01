import { consultaGithub, TTL, validarCache, nombreValido, type Consulta, type Repositorio, repositorios } from './modelo';
import { servicioCatalogo, limpiarErrorBiblioteca } from './catalogoServicio';

type Entrada = { fecha: number; repos: Repositorio[]; parcial: boolean };
type Almacen = Pick<Storage, 'getItem' | 'setItem'>;
export type Peticion = (url: URL, opciones?: RequestInit) => Promise<Response>;
export type Resultado = Entrada & { cache: boolean; aviso: string };
const CLAVE = 'quimera-skills-v1';

export function crearServicio({ peticion = fetch, almacen, ahora = Date.now, conectado = () => navigator.onLine }: {
  peticion?: Peticion; almacen?: Almacen; ahora?: () => number; conectado?: () => boolean;
} = {}) {
  let entradas: Record<string, Entrada> = {};
  let intentos: number[] = [];
  let bloqueo = 0;
  let activa = false;
  let persistente = true;
  function leer(soloPresupuesto = false) {
    try {
      const datos = JSON.parse(almacen?.getItem(CLAVE) ?? 'null');
      if (!datos || typeof datos !== 'object') return;
      if (!soloPresupuesto) entradas = Object.fromEntries(Object.entries(datos.entradas ?? {}).slice(-12).filter((par): par is [string, Entrada] => {
        const e = par[1] as Entrada | null;
        return par[0].length <= 400 && !!e && Number.isFinite(e.fecha) && e.fecha <= ahora()
          && validarCache(e.repos) && typeof e.parcial === 'boolean';
      }));
      if (Array.isArray(datos.intentos)) {
        const guardados: number[] = datos.intentos.filter((n: unknown) => typeof n === 'number' && Number.isFinite(n) && n > ahora() - TTL && n <= ahora()).slice(-60);
        intentos = intentos.filter(n => n > ahora() - TTL);
        if (guardados.length >= intentos.length) intentos = guardados.sort((a, b) => a - b);
      }
      bloqueo = Math.max(bloqueo, Number.isFinite(datos.bloqueo) ? datos.bloqueo : 0);
    } catch { /* Una caché corrupta no impide consultar. */ }
  }
  function guardar() {
    try {
      entradas = Object.fromEntries(Object.entries(entradas).sort((a, b) => a[1].fecha - b[1].fecha).slice(-12));
      almacen?.setItem(CLAVE, JSON.stringify({ entradas, intentos, bloqueo }));
      persistente = !!almacen;
    } catch { persistente = false; }
  }
  leer();

  async function consultar(consulta: Consulta, signal?: AbortSignal): Promise<Resultado> {
    const q = consultaGithub(consulta, ahora());
    // También recupera el presupuesto que dejó otra ventana de Quimera.
    leer(true);
    const anterior = entradas[q];
    const salida = (e: Entrada, cache: boolean, aviso = ''): Resultado => ({ ...e, cache,
      aviso: [aviso, e.parcial ? 'GitHub devolvió resultados parciales.' : '', !persistente ? 'No se pudo guardar la caché local.' : ''].filter(Boolean).join(' ') });
    const respaldo = (aviso: string) => {
      if (anterior) return salida(anterior, true, aviso);
      throw new Error(aviso);
    };
    if (!conectado()) return respaldo('Sin conexión. Se muestran los últimos datos guardados, si existen.');
    if (anterior && ahora() - anterior.fecha < TTL) return salida(anterior, true);
    intentos = intentos.filter(n => n > ahora() - TTL);
    const minutos = intentos.filter(n => n > ahora() - 60_000);
    const limite = Math.max(bloqueo, minutos.length >= 10 ? minutos[0] + 60_000 : 0, intentos.length >= 60 ? intentos[0] + TTL : 0);
    if (limite > ahora()) return respaldo(`Límite de consultas. Reintenta después de ${new Date(limite).toLocaleTimeString('es')}.`);
    if (activa) return respaldo('Ya hay una consulta en curso. Espera a que termine.');
    signal?.throwIfAborted();
    activa = true;
    intentos.push(ahora());
    guardar();
    const control = new AbortController();
    const cancelar = () => control.abort();
    signal?.addEventListener('abort', cancelar, { once: true });
    const plazo = setTimeout(cancelar, 12_000);
    try {
      const url = new URL('https://api.github.com/search/repositories');
      url.search = new URLSearchParams({ q, sort: 'stars', order: 'desc', per_page: '30' }).toString();
      const respuesta = await peticion(url, { signal: control.signal, credentials: 'omit', referrerPolicy: 'no-referrer', redirect: 'error',
        headers: { Accept: 'application/vnd.github+json' } });
      const reset = Number(respuesta.headers.get('x-ratelimit-reset')) * 1000;
      const retry = respuesta.headers.get('retry-after');
      const espera = retry ? (/^\d+$/.test(retry) ? ahora() + Number(retry) * 1000 : Date.parse(retry)) : 0;
      if (respuesta.status === 403 || respuesta.status === 429 || respuesta.headers.get('x-ratelimit-remaining') === '0') {
        bloqueo = Math.max(ahora() + 60_000, Number.isFinite(reset) ? reset : 0, Number.isFinite(espera) ? espera : 0);
        guardar();
      }
      if (!respuesta.ok) {
        return respaldo(respuesta.status === 403 || respuesta.status === 429
          ? 'GitHub limitó las consultas. Espera al menos un minuto y vuelve a intentar.'
          : 'GitHub no pudo completar la consulta. Vuelve a intentar más tarde.');
      }
      const datos = await respuesta.json();
      const entrada = { fecha: ahora(), repos: repositorios(datos), parcial: datos.incomplete_results === true };
      entradas[q] = entrada;
      guardar();
      return salida(entrada, false);
    } catch {
      signal?.throwIfAborted();
      return respaldo('No se pudo conectar con GitHub. Revisa la conexión y vuelve a intentar.');
    } finally {
      clearTimeout(plazo);
      signal?.removeEventListener('abort', cancelar);
      activa = false;
    }
  }
  return { consultar };
}

let servicio: { consultar: (consulta: Consulta, signal?: AbortSignal) => Promise<Resultado> } | undefined;
export function servicioSkills() {
  if (!servicio) {
    if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
      servicio = {
        async consultar(consulta: Consulta, signal?: AbortSignal): Promise<Resultado> {
          signal?.throwIfAborted();
          // Valida los parámetros en el cliente antes de invocar el backend nativo.
          consultaGithub(consulta, Date.now());
          try {
            const resultado = await servicioCatalogo().consultarGithub(consulta, false);
            signal?.throwIfAborted();
            return resultado;
          } catch (e) {
            signal?.throwIfAborted();
            throw new Error(limpiarErrorBiblioteca(e, 'No se pudo consultar GitHub.'));
          }
        },
      };
    } else {
      let almacen: Storage | undefined;
      try { almacen = localStorage; } catch { /* Sigue disponible en memoria. */ }
      servicio = crearServicio({ almacen });
    }
  }
  return servicio;
}

export async function abrirRepositorio(repo: Repositorio) {
  if (!nombreValido(repo.autor, repo.nombre)) throw new Error('Repositorio no válido.');
  const url = `https://github.com/${repo.autor}/${repo.nombre}`;
  if ('__TAURI_INTERNALS__' in window) {
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('skills_abrir_repositorio', { autor: repo.autor, nombre: repo.nombre });
  } else window.open(url, '_blank', 'noopener,noreferrer');
}

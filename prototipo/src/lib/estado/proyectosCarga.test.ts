import { expect, test } from 'bun:test';
import { conPlazo } from '../util/conPlazo';
import { normalizarErrorServidor } from './servidor';

async function preparar() {
  // Ejecuta la función de producción con lecturas aisladas, sin arrancar Svelte ni servicios.
  const fuente = await Bun.file(new URL('./proyectos.svelte.ts', import.meta.url)).text();
  const inicio = fuente.indexOf('let cargaProyectos = 0;');
  const fin = fuente.indexOf('\n/**', inicio);
  const deps = {
    authFde: { usuario: {} as object | null },
    proyectos: { cargando: false, cargado: false, error: null as ReturnType<typeof normalizarErrorServidor> | null, lista: [] as unknown[] },
    propuesta: { fase: 'lista', datos: null },
    dispositivos: { error: null },
    cargarDispositivos: async () => {},
    servicios: { listarProyectos: async (): Promise<unknown[]> => [{ id: 'actual' }], propuestaPendiente: async (): Promise<unknown> => null },
    cargarEnlacesProyecto: async (): Promise<Record<string, string>> => ({}),
    aplicarEnlaces: (lista: unknown[]) => lista,
    importadosLocales: (): unknown[] => [],
    normalizarErrorServidor,
    conPlazo: <T>(p: Promise<T>, mensaje: string) => conPlazo(p, mensaje, 5),
  };
  const codigo = fuente.slice(inicio, fin).replace('export async', 'async');
  const cargar = new Function('deps', new Bun.Transpiler({ loader: 'ts' }).transformSync(`
    const { authFde, proyectos, propuesta, dispositivos, servicios, normalizarErrorServidor, aplicarEnlaces, conPlazo } = deps;
    const cargarDispositivos = () => deps.cargarDispositivos();
    const cargarEnlacesProyecto = () => deps.cargarEnlacesProyecto();
    const importadosLocales = () => deps.importadosLocales();
    ${codigo}
    return cargarProyectos;
  `))(deps) as () => Promise<boolean>;
  return { deps, cargar };
}

test('cada lectura pendiente termina en error recuperable y permite reintentar', async () => {
  for (const etapa of ['dispositivos', 'proyectos', 'propuesta', 'enlaces']) {
    const { deps, cargar } = await preparar();
    const pendiente = () => new Promise<never>(() => {});
    if (etapa === 'dispositivos') deps.cargarDispositivos = pendiente;
    if (etapa === 'proyectos') deps.servicios.listarProyectos = pendiente;
    if (etapa === 'propuesta') deps.servicios.propuestaPendiente = pendiente;
    if (etapa === 'enlaces') deps.cargarEnlacesProyecto = pendiente;
    expect(await cargar()).toBe(false);
    expect(deps.proyectos.cargando).toBe(false);
    expect(deps.proyectos.cargado).toBe(true);
    expect(deps.proyectos.error?.mensaje).toContain('Reintenta');
    if (etapa === 'enlaces') expect(deps.proyectos.lista).toEqual([{ id: 'actual' }]);
    deps.cargarDispositivos = async () => {};
    deps.servicios.listarProyectos = async () => [{ id: 'recuperado' }];
    deps.servicios.propuestaPendiente = async () => null;
    deps.cargarEnlacesProyecto = async () => ({});
    expect(await cargar()).toBe(true);
    expect(deps.proyectos.lista).toEqual([{ id: 'recuperado' }]);
    expect(deps.proyectos.error).toBeNull();
  }
});

test('salir durante dispositivos finaliza la carga sin publicar datos de la sesión anterior', async () => {
  const { deps, cargar } = await preparar();
  deps.cargarDispositivos = async () => { deps.authFde.usuario = null; };
  expect(await cargar()).toBe(false);
  expect(deps.proyectos.cargando).toBe(false);
  expect(deps.proyectos.lista).toEqual([]);
});

test('conserva el diagnóstico del servicio para mostrarlo y permite recuperar la carga', async () => {
  const { deps, cargar } = await preparar();
  deps.servicios.listarProyectos = async () => {
    throw { tipo: 'sin_token', mensaje: 'Guarda el token de Quimera' };
  };
  expect(await cargar()).toBe(false);
  expect(deps.proyectos.error).toEqual({ tipo: 'sin_token', mensaje: 'Guarda el token de Quimera' });
  expect(deps.proyectos.cargando).toBe(false);
  deps.servicios.listarProyectos = async () => [{ id: 'recuperado' }];
  expect(await cargar()).toBe(true);
  expect(deps.proyectos.error).toBeNull();
  expect(deps.proyectos.lista).toEqual([{ id: 'recuperado' }]);
});

test('una respuesta vieja no pisa una carga nueva ni su estado', async () => {
  const { deps, cargar } = await preparar();
  let resolver!: (lista: unknown[]) => void;
  deps.servicios.listarProyectos = () => new Promise(resolve => { resolver = resolve; });
  const vieja = cargar();
  await Promise.resolve(); await Promise.resolve(); await Promise.resolve();
  deps.servicios.listarProyectos = async () => [{ id: 'nuevo' }];
  expect(await cargar()).toBe(true);
  resolver([{ id: 'viejo' }]);
  expect(await vieja).toBe(false);
  expect(deps.proyectos.lista).toEqual([{ id: 'nuevo' }]);
  expect(deps.proyectos.cargando).toBe(false);
});


test('mantiene los proyectos locales durante un fallo del servicio y al recuperar la conexión', async () => {
  const { deps, cargar } = await preparar();
  deps.importadosLocales = () => [{ id: 'importado' }];
  deps.servicios.listarProyectos = async () => { throw { tipo: 'sin_conexion' }; };
  expect(await cargar()).toBe(false);
  expect(deps.proyectos.lista).toEqual([{ id: 'importado' }]);
  deps.servicios.listarProyectos = async () => [{ id: 'servidor' }];
  expect(await cargar()).toBe(true);
  expect(deps.proyectos.lista).toEqual([{ id: 'servidor' }, { id: 'importado' }]);
});

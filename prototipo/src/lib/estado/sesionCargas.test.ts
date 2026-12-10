import { expect, test } from 'bun:test';
import { prepararRunasSvelteEnBun } from '$lib/test/runesBun';
import { configurarServicios, restablecerServicios, servicios } from '$lib/servicios';
import type { Trabajo, AvisoFde, Reunion, Dispositivo, PerfilFde } from '$lib/tipos';

prepararRunasSvelteEnBun();
const { authFde, invalidarSesionEscritorio } = await import('./authEscritorio.svelte');
const { cargarTrabajos, trabajos } = await import('./trabajos.svelte');
const { cargarAvisos, avisos, detenerRealtimeAvisos } = await import('./avisos.svelte');
const { cargarReuniones, reuniones } = await import('./reuniones.svelte');
const { cargarDispositivos, dispositivos } = await import('./dispositivos.svelte');
const perfil: PerfilFde = { id: 'perfil-prueba', nombre: 'Prueba', iniciales: 'P', verificado: false, especialidad: '', pais: '', idiomas: [], puntuacion: 0, nivel: '', senales: [], recientes: [] };
const usuario = (id: string) => ({ id, correo: `${id}@ejemplo.com`, nombre: id, esFde: false });
function diferida<T>() {
  let resolver!: (v: T) => void, rechazar!: (e: Error) => void;
  const promesa = new Promise<T>((resolve, reject) => { resolver = resolve; rechazar = reject; });
  return { promesa, resolver, rechazar };
}

test('salir de A, entrar con B y volver a A descarta datos y errores de las cargas originales', async () => {
  const t = diferida<Trabajo[]>(), a = diferida<AvisoFde[]>(), r = diferida<Reunion[]>(), d = diferida<Dispositivo[]>();
  configurarServicios({ ...servicios, listarTrabajos: () => t.promesa, obtenerPerfilFde: async () => perfil,
    listarAvisos: () => a.promesa, listarReuniones: () => r.promesa, listarDispositivos: () => d.promesa });
  try {
    authFde.usuario = usuario('A');
    const pendientes = [cargarTrabajos(), cargarAvisos(), cargarReuniones(), cargarDispositivos()];
    invalidarSesionEscritorio();
    authFde.usuario = usuario('B');
    configurarServicios({ ...servicios, listarTrabajos: async () => [], obtenerPerfilFde: async () => perfil,
      listarAvisos: async () => [], listarReuniones: async () => [], listarDispositivos: async () => [] });
    await Promise.all([cargarTrabajos(), cargarAvisos(), cargarReuniones(), cargarDispositivos()]);
    expect(trabajos.lista).toEqual([]); expect(avisos.lista).toEqual([]);
    authFde.usuario = usuario('A');
    t.resolver([{ id: 'privado-A' } as Trabajo]);
    a.rechazar(Error('Error privado de la sesión anterior'));
    r.resolver([{ id: 'reunion-A' } as Reunion]);
    d.resolver([{ id: 'movil-A' } as Dispositivo]);
    await Promise.all(pendientes);
    expect(trabajos.lista).toEqual([]); expect(trabajos.error).toBeNull();
    expect(avisos.lista).toEqual([]); expect(avisos.error).toBeNull(); expect(avisos.bannerActivo).toBeNull();
    expect(reuniones.lista).toEqual([]); expect(dispositivos.lista).toEqual([]);
  } finally { invalidarSesionEscritorio(); detenerRealtimeAvisos(); restablecerServicios(); }
});

test('la cadena inicial de App no carga tareas ni cambia navegación después de salir', async () => {
  const fuente = (await Bun.file(new URL('../../App.svelte', import.meta.url)).text()).replace(/\r\n?/g, '\n');
  const inicio = fuente.indexOf('  $effect(() => {\n    if (rapido) return;');
  const efecto = fuente.slice(inicio, fuente.indexOf('  // La primera vez', inicio));
  const carga = diferida<boolean>();
  let detener!: () => void, tareas = 0;
  const deps = { $effect: (f: () => () => void) => { detener = f(); }, untrack: (f: () => void) => f(), authFde,
    rapido: false, estresPintado: false, auxiliar: false, etiqueta: 'main', detenerRealtimeAvisos: () => {}, trabajos, avisos, dispositivos, cargarProyectos: () => carga.promesa,
    cargarReuniones: async () => {}, cargarTareas: async () => { tareas++; },
    nav: { seccion: 'proyectos', proyecto: null }, tareasVisibles: () => [], irProyecto: () => { throw Error('No debe navegar'); } };
  authFde.usuario = usuario('A');
  try {
    new Function(...Object.keys(deps), new Bun.Transpiler({ loader: 'ts' }).transformSync(`let entradaElegida = false; ${efecto}`))(...Object.values(deps));
    invalidarSesionEscritorio(); detener();
    authFde.usuario = usuario('B');
    carga.resolver(true);
    await Promise.resolve(); await Promise.resolve();
    expect(tareas).toBe(0);
  } finally { invalidarSesionEscritorio(); }
});

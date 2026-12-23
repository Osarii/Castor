<script lang="ts">
  import '@fontsource/barlow-condensed/600.css';
  import '@fontsource/barlow-condensed/700.css';
  import '@fontsource/dm-sans/400.css';
  import '@fontsource/dm-sans/500.css';
  import '@fontsource/dm-sans/600.css';
  import '@fontsource/dm-sans/700.css';
  import '../../src/app.css';
  import { iniciarAccesibilidad } from '../../src/lib/estado/accesibilidad.svelte';
  import { authFde } from '../../src/lib/estado/authEscritorio.svelte';
  import { chats, proyectos, tareasUI } from '../../src/lib/estado';
  import { usarNavegacion } from '../../src/lib/estado/navegacion.svelte';
  import Principal from '../../src/lib/shell/Principal.svelte';
  import Inspector from '../../src/lib/modulos/inspector/Inspector.svelte';
  import type { Cambio } from '../../src/lib/modulos/inspector/servicio';
  import type { LineaDiff } from '../../src/lib/servicios/vistaCambios';
  import type { Proyecto } from '../../src/lib/tipos';

  const estado = new URLSearchParams(location.search).get('estado') ?? 'archivo';
  const esVacio = estado === 'vacio';
  const esError = estado === 'error';
  const integrada = estado.startsWith('integrada');
  const modo = estado.includes('cambios') ? 'cambios' : 'archivos';
  const cambiosEjemplo: Cambio[] = [
    { ruta: 'README.md', estado: ' M', aviso: null },
    { ruta: 'src/app.ts', estado: 'M ', aviso: null },
    { ruta: 'src/rutas.ts', estado: '??', aviso: null },
    { ruta: 'config.local', estado: ' M', aviso: 'Este archivo está protegido.' },
  ];
  const diferencias: LineaDiff[] = [
    { tipo: 'igual', contenido: '# Vigilia de libros', num_antes: 1, num_despues: 1 },
    { tipo: 'quitada', contenido: 'Guardá las lecturas pendientes.', num_antes: 2, num_despues: null },
    { tipo: 'agregada', contenido: 'Guardá las lecturas pendientes y las notas por capítulo.', num_antes: null, num_despues: 2 },
  ];

  const listaProyectos: Proyecto[] = esVacio ? [] : [
    {
      id: 'vigilia', nombre: 'Vigilia de libros', iniciales: 'V', color: 'var(--txt)', estado: 'curso',
      estadoTexto: '', subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] },
      etapas: [], tareas: [], dispositivo: '', repo: '/ejemplos/vigilia',
    },
    {
      id: 'agenda', nombre: 'Agenda de partidos', iniciales: 'A', color: 'var(--txt)', estado: 'ok',
      estadoTexto: '', subtitulo: '', x: 0, y: 0, resumen: { texto: '', pasos: 0, filas: [] },
      etapas: [], tareas: [], dispositivo: '', repo: '/ejemplos/agenda',
    },
  ];

  iniciarAccesibilidad();
  authFde.usuario = { id: 'ensayo', correo: 'prueba@quimera.local', nombre: 'Osarii', github: 'osarii', nombreGithub: 'Osarii', esFde: true } as typeof authFde.usuario;
  proyectos.lista = listaProyectos;
  proyectos.cargado = !esError;
  proyectos.error = esError ? { tipo: 'servidor', mensaje: 'No se pudo leer la lista de proyectos.' } : null;
  chats.contextos = { vigilia: { repo: '/ejemplos/vigilia', base_commit: '', archivos_codigo: [], archivos_pruebas: [] } };
  tareasUI.objetivos = [];
  tareasUI.cargado = true;

  Object.assign(window, {
    responderEnsayoInspector(comando: string, args?: { ruta?: string; indice?: boolean }) {
      if (comando === 'listar_proyectos' && esError) throw new Error('No se pudo leer la lista de proyectos.');
      if (comando === 'inspector_cambios') {
        if (estado === 'cambios-error') throw new Error('No se pudo leer el repositorio.');
        return estado === 'cambios-vacio' ? [] : cambiosEjemplo;
      }
      if (comando === 'inspector_diff') return args?.indice ? diferencias.slice(0, 1) : diferencias;
      if (comando === 'inspector_arbol') {
        if (args?.ruta === 'src') {
          return {
            limitado: false,
            entradas: [
              { nombre: 'app.ts', ruta: 'src/app.ts', carpeta: false, aviso: null },
              { nombre: 'rutas.ts', ruta: 'src/rutas.ts', carpeta: false, aviso: null },
            ],
          };
        }
        return {
          limitado: false,
          entradas: [
            { nombre: 'src', ruta: 'src', carpeta: true, aviso: null },
            { nombre: 'README.md', ruta: 'README.md', carpeta: false, aviso: null },
            { nombre: 'config.local', ruta: 'config.local', carpeta: false, aviso: 'Este archivo está protegido.' },
            { nombre: 'package.json', ruta: 'package.json', carpeta: false, aviso: null },
          ],
        };
      }
      if (comando === 'inspector_contenido') {
        if (estado.endsWith('archivo-error')) throw new Error('No se pudo leer el archivo.');
        if (args?.ruta === 'src/app.ts') return 'export const nombre = "Vigilia de libros";';
        if (args?.ruta === 'src/rutas.ts') return 'export const rutas = ["/lecturas", "/notas"];';
        if (args?.ruta === 'package.json') return '{ "name": "vigilia-de-libros" }';
        return `# Vigilia de libros\n\nAplicación para llevar lecturas pendientes y notas por capítulo.\n\n## Comandos\n\n- bun test\n- bun run check\n`;
      }
      if (comando === 'objetivos') return [];
      if (comando === 'agentes_registro') return [];
      if (['api_keys_listar', 'cuentas_agente_listar'].includes(comando)) return [];
      return null;
    },
  });

  usarNavegacion().irSeccion('inspector');

  function abrirEstado(nodo: HTMLElement) {
    let cambiarVista = modo === 'cambios' && !integrada;
    const nombre = estado === 'protegido' ? 'config.local' : ['archivo', 'archivo-error', 'cambios', 'integrada', 'integrada-archivo-error', 'integrada-cambios'].includes(estado) ? 'README.md' : '';
    if (!cambiarVista && !nombre) return;
    const observador = new MutationObserver(() => {
      if (cambiarVista) {
        const controles = nodo.querySelector('[aria-label="Vista del inspector"]');
        const boton = [...controles?.querySelectorAll('button') ?? []].find(b => b.textContent === 'Cambios');
        if (!boton) return;
        cambiarVista = false;
        boton.click();
        if (!nombre) observador.disconnect();
        return;
      }
      const boton = [...nodo.querySelectorAll<HTMLButtonElement>('[data-fila]')].find(b => b.title === nombre || b.textContent?.includes(nombre));
      if (!boton) return;
      observador.disconnect();
      boton.click();
    });
    observador.observe(nodo, { subtree: true, childList: true });
    return { destroy: () => observador.disconnect() };
  }
</script>

<div class="app-shell" use:abrirEstado>
  {#if integrada}
    <div class="estilo-proyecto" id="seccion-activa">
      <Inspector repo="/ejemplos/vigilia" modoInicial={modo} />
    </div>
  {:else}<Principal />{/if}
</div>

<style>
  .app-shell { display: flex; height: 100dvh; overflow: hidden; background: var(--hoy-fondo); }
  .estilo-proyecto { flex: 1; min-width: 0; container: ventana / inline-size; }
</style>

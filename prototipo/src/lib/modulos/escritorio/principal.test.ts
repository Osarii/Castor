import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import { panelesHerramientas, panelesCuotas, cargadoresPaneles } from '../registro';
import { alternarBarra } from './barraModelo';

const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();
const dock = await leer('../../shell/BarraEscritorio.svelte');
const ventana = await leer('../../shell/Ventana.svelte');
const panda = await leer('../asistente/EntradaAsistente.svelte');
const uso = await leer('../../shell/UsoIa.svelte');
const titulo = await leer('../../shell/BarraTitulo.svelte');

test('plegar solo cierra el menú, guarda la preferencia y conserva el foco y los objetivos del recorrido', () => {
  const cuerpo = dock.replaceAll("import.meta.env.VITE_DIAG !== '1' || ", '').split('  function alternarDespliegue(evento?: MouseEvent) {')[1].split('\n  }')[0];
  const ejecutar = new Function('evento', 'alternarBarra', 'guardarBarra', 'plegar', 'estado', `let abierto = true; let desplegada = estado; ${cuerpo}; return { abierto, desplegada };`);
  for (const inicial of [true, false]) {
    let guardada: boolean | undefined, foco = 0;
    const resultado = ejecutar(undefined, alternarBarra, (valor: boolean) => guardada = valor, { focus: () => foco++ }, inicial);
    expect(resultado).toEqual({ abierto:false, desplegada:!inicial });
    expect(guardada).toBe(!inicial);
    expect(foco).toBe(1);
    guardada = undefined;
    expect(ejecutar({ isTrusted: false }, alternarBarra, (valor: boolean) => guardada = valor, { focus() {} }, inicial).desplegada).toBe(!inicial);
    expect(guardada).toBeUndefined();
  }
  expect(dock).toContain('aria-expanded={desplegada} aria-controls="contenido-barra-inferior"');
  expect(dock).toContain('id="contenido-barra-inferior" inert={!desplegada}');
  const atencion = dock.split('<div class="grupo-atencion"')[1];
  for (const objetivo of ['necesitan', 'trabajando']) expect(atencion).toContain(`data-recorrido={!atencionDesplegada ? '${objetivo}' : undefined}`);
  expect(dock.match(/<svelte:window[^>]+>/)?.[0]).not.toContain('onkeydown');
});

test('atención se pliega con preferencia propia, foco y contadores visibles para el recorrido', () => {
  const cuerpo = dock.replaceAll("import.meta.env.VITE_DIAG !== '1' || ", '').split('  function alternarAtencion(evento?: MouseEvent) {')[1].split('\n  }')[0];
  const ejecutar = new Function('evento', 'alternarBarra', 'guardarBarra', 'CLAVE_ATENCION', 'plegarAtencion', 'estado', `let atencionDesplegada = estado; ${cuerpo}; return atencionDesplegada;`);
  for (const inicial of [true, false]) {
    let guardada: unknown, foco = 0;
    expect(ejecutar(undefined, alternarBarra, (valor: boolean, clave: string) => guardada = [valor, clave], 'atencion', { focus: () => foco++ }, inicial)).toBe(!inicial);
    expect(guardada).toEqual([!inicial, 'atencion']);
    expect(foco).toBe(1);
    guardada = undefined;
    expect(ejecutar({ isTrusted: false }, alternarBarra, (valor: boolean) => guardada = valor, 'atencion', { focus() {} }, inicial)).toBe(!inicial);
    expect(guardada).toBeUndefined();
  }
  expect(dock).toContain('$state(cargarBarra(CLAVE_ATENCION))');
  expect(dock).toContain('aria-expanded={atencionDesplegada} aria-controls="contenido-barra-atencion"');
  expect(dock).toContain('id="contenido-barra-atencion" inert={!atencionDesplegada}');
  const resumen = dock.split('class="plegar-barra resumen-atencion"')[1].split('</button>')[0];
  expect(resumen).toContain('onclick={alternarAtencion}');
  expect(resumen).toContain('{resumenAtencion}');
  expect(resumen).toContain('{trabajando} trabajando');
  for (const objetivo of ['necesitan', 'trabajando']) {
    expect(resumen).toContain(`data-recorrido={!atencionDesplegada ? '${objetivo}' : undefined}`);
    expect(dock).toContain(`data-recorrido={atencionDesplegada ? '${objetivo}' : undefined}`);
  }
  const contenido = dock.split('id="contenido-barra-atencion"')[1].split('</nav>')[0];
  expect(contenido).toContain('{#if atencionDesplegada}');
  expect(contenido).toContain('class="contenido-atencion" transition:desplegar');
  expect(contenido).toContain("import('./UsoIa.svelte')");
  expect(uso).not.toMatch(/setInterval|setTimeout|onMount|consultar/);
});

test('ambos acordeones pliegan su superficie sin saltar de ancho ni desmontarse antes de la salida', () => {
  expect(dock).toContain('class="contenido-barra" transition:desplegar');
  expect(dock).toContain('class="contenido-atencion" transition:desplegar');
  expect(dock).not.toMatch(/\.grupo-(?:lanzador|atencion)\.plegada[^}]*width:auto/);
  expect(dock).toContain('.grupo-lanzador,.grupo-atencion{gap:0}');
  expect(dock).toContain('.resumen-abierto,.resumen-cerrado{grid-area:1/1;');
  expect(dock).toContain('class="resumen-abierto" aria-hidden={!atencionDesplegada}');
  expect(dock).toContain('class="resumen-cerrado" aria-hidden={atencionDesplegada}');
  expect(dock).not.toContain('.grupo-atencion{align-self:stretch}');
  const atencion = dock.split('id="contenido-barra-atencion"')[1];
  expect(atencion.indexOf("{#await import('./UsoIa.svelte')}" )).toBeLessThan(atencion.indexOf('class="contenido-atencion" transition:desplegar'));
  expect(atencion.match(/transition:desplegar\|global/g)).toHaveLength(2);
  expect(dock).toContain('.cargando-uso{position:absolute;opacity:0;pointer-events:none}');
});

// Contratos de disposición del CSS de producción; no sustituyen una medición en WebKit.
test('dock: tres grupos en flujo, sin reserva fija ni panda superpuesto', () => {
  expect(dock).toContain('grid-template-columns:minmax(0,1fr) minmax(16rem,24rem) minmax(0,1fr)');
  expect(dock).toContain('class="centro-asistente">{@render mascota()}');
  expect(dock).not.toContain('gap:18rem');
  expect(ventana).not.toMatch(/entrada-asistente[^}]*position:absolute/);
  expect(dock).toContain('max-height:42dvh; overflow-y:auto');
  expect(dock).toContain('min-width:0');
  expect(dock).toContain("import('./UsoIa.svelte')");
  expect(dock).not.toContain("import UsoIa from");
});

test('las reglas de reflujo escalan con texto al 150 %, sin ocultar acciones', () => {
  const limites = [...dock.matchAll(/@container barra-ventanas \(max-width:([\d.]+)rem\)/g)].map(m => +m[1]);
  expect(limites).toContain(68);
  expect(limites).toContain(38);
  // A 150 %, 1366 px cae en dos filas y 800 px en una columna (rem raíz de 24 px).
  expect(1366 / 24).toBeLessThan(68);
  expect(800 / 24).toBeLessThan(38);
  expect(dock).toContain('grid-column:1/-1;grid-row:1');
  expect(dock).not.toMatch(/\.anadir-panel span[^}]*display:none/);
  expect(uso).toMatch(/\.isla\{[^}]*flex-wrap:wrap/);
  expect(uso).not.toMatch(/height:32px|\.resumen[^}]*display:none/);
  expect(titulo).not.toMatch(/\.base[^}]*display:none/);
});

test('herramientas distintas, registradas y cargadas solo al abrir', async () => {
  expect(panelesHerramientas.map(p => p.id)).toEqual(['automatizaciones', 'terminal', 'inspector', 'notas', 'skills']);
  expect(new Set(panelesHerramientas.map(p => p.icono)).size).toBe(5);
  expect(Object.keys(cargadoresPaneles).sort()).toEqual([...panelesHerramientas, ...panelesCuotas].map(p => p.id).sort());
  const paneles = await leer('../../shell/PanelesEscritorio.svelte');
  expect(paneles).toContain('cargadoresPaneles[id]');
  expect(paneles).toContain('mensajesPaneles[id]');
  expect(dock).toContain("['terminal', 'navegador', 'inspector', 'notas']");
  expect(dock.match(/<Icono nombre="mas"/g)).toHaveLength(1);
  const iconos = await leer('../../ui/Icono.svelte');
  expect(iconos).toContain('portatil: Terminal, monitor: Monitor');
});

test('el menú escapa del scroll del dock y permite teclado con retorno de foco', () => {
  expect(dock).toContain('<Portal><div transition:suave bind:this={menu}');
  expect(dock).toContain('!menu?.contains(e.target as Node)');
  const cuerpo = dock.split('function teclado(e: KeyboardEvent) {')[1].split('  function mostrarEscritorio')[0];
  const botones = [0, 1, 2].map(i => ({ focus: () => { enfocado = i; } }));
  let enfocado = 0, abierto = true, devuelto = false;
  const teclado = new Function('menu', 'document', 'boton', 'evento', `let abierto = true; function teclado(e) {${cuerpo.slice(0, cuerpo.lastIndexOf('}')).replace(/<HTMLButtonElement>/g, '').replace(' as HTMLButtonElement', '')}} teclado(evento); return abierto;`);
  const probar = (key: string) => teclado({ querySelectorAll: () => botones }, { activeElement: botones[enfocado] }, { focus: () => devuelto = true }, { key, preventDefault() {} });
  probar('ArrowUp'); expect(enfocado).toBe(2);
  probar('ArrowDown'); expect(enfocado).toBe(0);
  probar('End'); expect(enfocado).toBe(2);
  probar('Home'); expect(enfocado).toBe(0);
  abierto = probar('Escape'); expect(abierto).toBe(false); expect(devuelto).toBe(true);
  expect(probar('Tab')).toBe(false);
});

test('el panda conserva su identidad compacto y el borrador requiere revisión', async () => {
  expect(panda).not.toContain('nombre="usuario"');
  expect(panda).toContain('<Panda {estado} />');
  expect(panda).toContain('mensajeInicial={borrador}');
  expect(panda).toContain('maxlength="3000"');
  const enviar = panda.match(/onsubmit=\{([^\n]+)\}/)?.[1] ?? '';
  expect(enviar).toContain('abierto = true');
  expect(enviar).not.toMatch(/invoke|fetch|consultar/);
  const chat = await leer('../asistente/Asistente.svelte');
  expect(chat).toContain('$state(untrack(() => mensajeInicial))');
});

test('los componentes nuevos y las barras son Svelte válido', async () => {
  for (const texto of [dock, ventana, panda, uso, titulo, await leer('./EscritorioVacio.svelte'), await leer('../inspector/PanelInspector.svelte')]) {
    expect(() => parse(texto, { modern: true })).not.toThrow();
  }
});

test('las cápsulas conservan superficie cuando el modo sólido quita el reflejo', async () => {
  for (const texto of [panda, titulo, await leer('./EscritorioVacio.svelte')]) {
    expect(texto).toContain('background:var(--glass-reflejo,none),var(--barra-cristal)');
    expect(texto).not.toContain('backdrop-filter:');
  }
});

test('abrir proyectos no deja el menú móvil abierto en escritorio', async () => {
  const vacio = await leer('./EscritorioVacio.svelte');
  const cuerpo = vacio.split('async function abrirProyectos() {')[1].split('  async function abrirPaneles')[0];
  const ejecutar = new Function('window', 'nav', 'mostrarPrincipal', 'irSeccion', 'tick', 'document', `return (async () => {${cuerpo.slice(0, cuerpo.lastIndexOf('}')).replace('<HTMLButtonElement>', '')}})()`);
  for (const movil of [false, true]) {
    const nav = { arbolVisible: false, menuMovil: false };
    let visible = false, seccion = '', enfocado = false;
    await ejecutar({ matchMedia: () => ({ matches: movil }) }, nav, () => visible = true, (s: string) => seccion = s, () => Promise.resolve(), { querySelector: () => ({ focus: () => enfocado = true }) });
    expect(nav).toEqual({ arbolVisible: !movil, menuMovil: movil });
    expect([visible, seccion, enfocado]).toEqual([true, 'proyectos', true]);
  }
});

test('los clics del diagnóstico no guardan preferencias y se carga solo con su bandera', async () => {
  expect(dock.match(/VITE_DIAG !== '1' \|\| evento\?\.isTrusted !== false/g)).toHaveLength(2);
  expect(dock.match(/onoutroend=\{\(e\) => terminarDespliegue\(e.currentTarget\)\}/g)).toHaveLength(3);
  expect(dock.match(/onintroend=\{\(e\) => terminarDespliegue\(e.currentTarget\)\}/g)).toHaveLength(3);
  const app = await leer('../../../App.svelte');
  expect(app).not.toContain("import Diagnostico from");
  expect(app).toContain("const diag = import.meta.env.VITE_DIAG === '1'");
  expect(app).toContain("{#if diag}{#await import('$lib/diag/Diagnostico.svelte')");
});

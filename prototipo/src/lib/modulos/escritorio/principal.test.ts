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
  expect(dock).toContain('id="contenido-barra-inferior" ancla={plegar} abierta={desplegada}');
  const atencion = dock.split('<div class="grupo-atencion"')[1];
  for (const objetivo of ['necesitan', 'trabajando']) expect(atencion).toContain(`data-recorrido={!atencionDesplegada ? '${objetivo}' : undefined}`);
  expect(dock.match(/<svelte:window[^>]+>/)?.[0]).not.toContain('onkeydown');
});

test('atención se pliega con preferencia propia, foco y contadores visibles para el recorrido', () => {
  const cuerpo = dock.replaceAll("import.meta.env.VITE_DIAG !== '1' || ", '').split('  function alternarAtencion(evento?: MouseEvent) {')[1].split('\n  }')[0];
  const ejecutar = new Function('evento', 'alternarBarra', 'guardarBarra', 'CLAVE_ATENCION', 'plegarAtencion', 'estado', `let usoSolicitado = false; let atencionDesplegada = estado; ${cuerpo}; return atencionDesplegada;`);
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
  expect(dock).toContain('id="contenido-barra-atencion" ancla={plegarAtencion} abierta={atencionDesplegada}');
  const resumen = dock.split('class="plegar-barra resumen-atencion"')[1].split('</button>')[0];
  expect(resumen).toContain('onclick={alternarAtencion}');
  expect(resumen).toContain('{resumenAtencion}');
  expect(resumen).toContain('{trabajando} trabajando');
  for (const objetivo of ['necesitan', 'trabajando']) {
    expect(resumen).toContain(`data-recorrido={!atencionDesplegada ? '${objetivo}' : undefined}`);
    expect(dock).toContain(`data-recorrido={atencionDesplegada ? '${objetivo}' : undefined}`);
  }
  const contenido = dock.split('id="contenido-barra-atencion"')[1].split('</nav>')[0];
  expect(contenido).toContain('{#if usoSolicitado}');
  expect(contenido).toContain('class="contenido-atencion"');
  expect(contenido).toContain("import('./UsoIa.svelte')");
  expect(uso).not.toMatch(/setInterval|setTimeout|onMount|consultar/);
});

test('ambos acordeones flotan y conservan el contenido entre aperturas', async () => {
  expect(dock.match(/<FlotanteBarra /g)).toHaveLength(2);
  expect(dock).not.toMatch(/transition:desplegar|terminarDespliegue|\{#if desplegada\}/);
  expect(dock).toContain('.resumen-abierto,.resumen-cerrado{grid-area:1/1;');
  expect(dock).toContain('class="resumen-abierto" aria-hidden={!atencionDesplegada}');
  expect(dock).toContain('class="resumen-cerrado" aria-hidden={atencionDesplegada}');
  expect(dock).toContain('if (atencionDesplegada) usoSolicitado = true;');
  expect(dock).toContain('<modulo.default visible={atencionDesplegada} />');
  const flotante = await leer('./FlotanteBarra.svelte');
  expect(flotante).toContain('position:fixed;');
  expect(flotante).toContain('popover="manual"');
  expect(flotante).toContain('inert={!abierta} aria-hidden={!abierta}');
  expect(flotante).toContain('background:var(--panel)');
  expect(flotante).toContain('overflow:auto;');
  expect(flotante).toContain('prefers-reduced-motion:reduce');
  expect(flotante).not.toMatch(/getComputedStyle|offsetHeight|\{#if abierta\}|will-change/);
  expect(flotante).toContain('transition:transform var(--t-acordeon) var(--e-out),opacity var(--t-acordeon) var(--e-out)');
  expect(flotante).toContain('return esperarSalida(capa, () => saliendo = false)');
  expect(uso).toContain('if (!visible) abierto = false;');
});

test('el recorrido sigue por encima de los acordeones en la capa superior', async () => {
  const guiado = await leer('../../shell/Recorrido.svelte');
  expect(guiado).toContain('<Portal>');
  expect(guiado).toContain('</Portal>');
  expect(() => parse(guiado, { modern: true })).not.toThrow();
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
  expect(panelesHerramientas.map(p => p.id)).toEqual(['cerebro', 'apps', 'automatizaciones', 'terminal', 'inspector', 'notas', 'skills']);
  expect(new Set(panelesHerramientas.map(p => p.icono)).size).toBe(7);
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
  expect(dock).toContain('<Portal><div transition:suave|global bind:this={menu}');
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

test('la píldora abre el diálogo y el borrador requiere revisión', async () => {
  const orbe = await leer('../asistente/OrbeEntrada.svelte');
  expect(orbe).toContain('nombre="destellos"');
  expect(panda + orbe).not.toContain('<Panda');
  expect(panda).toContain('mensajeInicial={borrador}');
  expect(orbe).toContain('maxlength="3000"');
  expect(orbe).toContain('onsubmit={(e) => { e.preventDefault(); enviar(); }}');
  const enviar = orbe.split('function enviar() {')[1].split('  function teclado')[0];
  expect(enviar).toContain('preparar()');
  expect(orbe).not.toMatch(/invoke|fetch|consultar/);
  const preparar = panda.match(/preparar=\{([^\n]+)\}/)?.[1] ?? '';
  expect(preparar).toContain('abierto = true');
  expect(preparar).not.toMatch(/invoke|fetch|consultar/);
  const chat = await leer('../asistente/Asistente.svelte');
  expect(chat).toContain('$state(untrack(() => mensajeInicial))');
  expect(chat).toContain('<Panda estado={estadoPanda} />');
});

test('los componentes nuevos y las barras son Svelte válido', async () => {
  for (const texto of [dock, ventana, panda, uso, titulo, await leer('../asistente/OrbeEntrada.svelte'),
    await leer('../asistente/TextoRespuesta.svelte'), await leer('../../ui/TrazaAgente.svelte'),
    await leer('./EscritorioVacio.svelte'), await leer('../inspector/PanelInspector.svelte')]) {
    expect(() => parse(texto, { modern: true })).not.toThrow();
  }
});

test('las cápsulas conservan superficie cuando el modo sólido quita el reflejo', async () => {
  for (const texto of [await leer('../asistente/OrbeEntrada.svelte'), titulo, await leer('./EscritorioVacio.svelte')]) {
    expect(texto).toContain('background:var(--glass-reflejo,none),var(--barra-cristal)');
    expect(texto).not.toContain('backdrop-filter:');
  }
});

test('abrir proyectos no deja el menú móvil abierto en escritorio', async () => {
  const vacio = await leer('./EscritorioVacio.svelte');
  const cuerpo = vacio.split('async function abrirProyectos() {')[1].split('</script>')[0];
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
  const app = await leer('../../../App.svelte');
  expect(app).not.toContain("import Diagnostico from");
  expect(app).toContain("const diag = import.meta.env.VITE_DIAG === '1'");
  expect(app).toContain("{#if diag}{#await import('$lib/diag/Diagnostico.svelte')");
});

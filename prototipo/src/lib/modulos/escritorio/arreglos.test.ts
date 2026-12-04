import { expect, test } from 'bun:test';

const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();

test('un único acceso permanente a Proyectos conserva el retorno de foco', async () => {
  const titulo = await leer('../../shell/BarraTitulo.svelte');
  const contenido = await leer('../../shell/ContenidoVentana.svelte');
  const arbol = await leer('../../shell/Arbol.svelte');
  expect(titulo).not.toContain('data-proyectos');
  expect(contenido.match(/data-proyectos/g)).toHaveLength(1);
  expect(contenido).toContain('{#if principal && movil.current}');
  expect(contenido).toContain('movil.current');
  expect(contenido).not.toContain('proyectos.lista.length');
  expect(arbol).toContain("ventana?.querySelector<HTMLButtonElement>('[data-proyectos]')");
  expect(arbol).toContain('?.focus({ preventScroll:true })');
  expect(await leer('../chat/VistaChat.svelte')).not.toContain('Ver proyecto');
});

test('el riel reserva el globo de aviso para tareas que necesitan atención', async () => {
  const riel = await leer('../../shell/Riel.svelte');
  expect(riel.match(/<small>/g)).toHaveLength(1);
  expect(riel).toContain('{#if necesitan}<small>{necesitan}</small>{/if}');
  expect(riel).toContain('{#if trabajando}<span class="actividad" aria-hidden="true"></span>{/if}');
  expect(riel).toContain('aria-label={trabajando ? `Tablero, ${trabajando} tareas en curso`');
  expect(riel).toMatch(/\.actividad\s*\{[^}]*background:var\(--ok\)/);
});

test('los antiguos iconos de panel del dock tienen dibujo y rótulo distintos', async () => {
  const dock = await leer('../../shell/BarraEscritorio.svelte');
  expect(dock).toContain('<Icono nombre="mosaico" /><span>Organizar</span>');
  expect(dock).toContain('<Icono nombre="monitor" /><span>Escritorio</span>');
});

test('actividad verde con icono y error rojo en los estados compartidos', async () => {
  expect(await leer('../../ui/base.css')).toContain('.pil.trabajando { color: var(--ok); background: var(--okf); }');
  const icono = await leer('../../shell/IconoEstado.svelte');
  expect(icono).toContain("'trabajando' ? LoaderCircle");
  expect(icono).toContain('svg.estado.trabajando){color:var(--ok)');
  expect(icono).toContain('svg.estado.error){color:var(--rojo)');
  expect(await leer('../../shell/VentanaEscritorio.svelte')).toContain('.estado-ventana.trabajando{color:var(--ok)}');
});

test('la píldora IA conserva el módulo por cuenta sin consultas globales', async () => {
  const uso = await leer('../../shell/UsoIa.svelte');
  const boton = uso.split('<button class="isla"')[1].split('</button>')[0];
  expect(boton).toContain('IA</span>');
  expect(boton).toContain('#each proveedores');
  expect(boton).toContain('Math.round(valor)');
  expect(boton).toContain('class="anillo"');
  expect(uso).not.toMatch(/setInterval|setTimeout|onMount|visibilitychange|invoke|limites_codex|uso_claude|uso_antigravity/);
  expect(uso).toContain('use:focoDialogo={cerrar}');
  expect(uso).toContain('onclick={cerrar}>Cerrar');
  expect(uso.indexOf('cargadoresPaneles.cuotas()')).toBeGreaterThan(uso.indexOf('{#if abierto}'));
  expect(uso).toContain('overflow:auto');
  const panel = await leer('../cuotas/PanelCuotas.svelte');
  expect(panel).toContain('<CuotaCuenta proveedor={cuenta.proveedor} cuenta={cuenta.id} />');
  expect(panel).not.toContain('servicioCuotas.consultar');
  const cuota = await leer('../cuotas/CuotaCuenta.svelte');
  expect(cuota).toContain('servicio.consultar(proveedor, cuenta)');
  expect(cuota).toContain('Reinicia:');
  expect(cuota).toContain('Sin dato');
});

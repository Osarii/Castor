import { expect, test } from 'bun:test';

const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();

test('un único acceso permanente a Proyectos conserva el retorno de foco', async () => {
  const titulo = await leer('../../shell/BarraTitulo.svelte');
  const riel = await leer('../../shell/Riel.svelte');
  const arbol = await leer('../../shell/Arbol.svelte');
  expect(titulo).not.toContain('data-proyectos');
  expect(riel.match(/data-proyectos/g)).toHaveLength(1);
  expect(riel).toContain('movil.current');
  expect(arbol).toContain("('[data-proyectos]')?.focus()");
  expect(await leer('../chat/VistaChat.svelte')).not.toContain('Ver proyecto');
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

test('IA muestra un botón compacto y consulta cuotas solo al abrir o actualizar', async () => {
  const uso = await leer('../../shell/UsoIa.svelte');
  const boton = uso.split('<button bind:this={boton}')[1].split('</button>')[0];
  expect(boton).toContain('Uso de IA');
  expect(boton).not.toMatch(/#each|%|anillo/);
  expect(uso).not.toMatch(/setInterval|onMount|visibilitychange/);
  expect(uso).toContain('use:focoDialogo={cerrar}');
  expect(uso).toContain('onclick={cerrar}>Cerrar');
  expect(uso).toContain('Reinicio sin dato');
});

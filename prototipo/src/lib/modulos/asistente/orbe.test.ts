import { expect, test } from 'bun:test';
import { mostrarResplandor, aplicarAcciones, leerPreferencias, reaccionAnterior } from './orbe';

test('migra preferencias del paseo conservando ocultar y reacciones', () => {
  for (const valor of [null, '{', 'null', '[]']) expect(leerPreferencias(valor)).toEqual({ reacciones: true, oculto: false });
  expect(leerPreferencias('{"x":9999,"pasear":false,"reacciones":false,"oculto":true}')).toEqual({ reacciones: false, oculto: true });
});

test('aplica en orden sin pedir geometría, animación, visibilidad ni foco', async () => {
  const eventos: string[] = [];
  expect(await aplicarAcciones(['Abrir proyectos', 'Tema claro'], () => true,
    a => { eventos.push(`aplica ${a}`); },
    (a, i) => { eventos.push(`${i + 1}/2 ${a}`); })).toBe(true);
  expect(eventos).toEqual(['1/2 Abrir proyectos', 'aplica Abrir proyectos', '2/2 Tema claro', 'aplica Tema claro']);
});

test('cancelación explícita antes de aplicar y entre acciones conserva lo aplicado', async () => {
  const aplicadas: number[] = [];
  let vigente = true;
  expect(await aplicarAcciones([1, 2], () => vigente, a => { aplicadas.push(a); }, () => { vigente = false; })).toBe(false);
  expect(aplicadas).toEqual([]);
  vigente = true;
  expect(await aplicarAcciones([1, 2], () => vigente, a => { aplicadas.push(a); vigente = false; }, () => {})).toBe(false);
  expect(aplicadas).toEqual([1]);
});

test('un error real de destino detiene las acciones restantes', async () => {
  const aplicadas: number[] = [];
  await expect(aplicarAcciones([1, 2, 3], () => true, a => {
    if (a === 2) throw Error('Destino cerrado');
    aplicadas.push(a);
  }, () => {})).rejects.toThrow('Destino cerrado');
  expect(aplicadas).toEqual([1]);
});

test('solo reacciona a hechos reales nuevos y retira los que desaparecen', () => {
  const anteriores = new Map<string, string>();
  const h = { id: 'fase', proyecto: 'p', titulo: 'Pruebas', estado: 'en_curso' };
  expect(reaccionAnterior(anteriores, [h])).toBeUndefined();
  for (const estado of ['verificada', 'fallida', 'necesita', 'completada']) {
    const fin = { ...h, estado };
    expect(reaccionAnterior(anteriores, [fin])).toEqual(fin);
    expect(reaccionAnterior(anteriores, [fin])).toBeUndefined();
  }
  reaccionAnterior(anteriores, []);
  expect(anteriores.size).toBe(0);
});

const entrada = await Bun.file(new URL('../asistente/EntradaAsistente.svelte', import.meta.url)).text();
const orbeEntrada = await Bun.file(new URL('./OrbeEntrada.svelte', import.meta.url)).text();
const chat = await Bun.file(new URL('./Asistente.svelte', import.meta.url)).text();

test('el atajo real abre con Ctrl o Meta y respeta repetición y diálogos', () => {
  const cuerpo = entrada.split('function teclado(e: KeyboardEvent) {')[1].split('  function irAviso')[0];
  let aperturas = 0, prevenidos = 0, modal = false;
  const teclado = new Function('document', 'alternar', `return function(e) {${cuerpo.slice(0, cuerpo.lastIndexOf('}'))}}`)(
    { querySelector: () => modal }, () => aperturas++);
  const evento = { metaKey: false, ctrlKey: true, altKey: true, shiftKey: false, code: 'KeyP', repeat: false, preventDefault: () => prevenidos++ };
  teclado(evento);
  teclado({ ...evento, ctrlKey: false, metaKey: true });
  teclado({ ...evento, repeat: true });
  teclado({ ...evento, altKey: false });
  modal = true; teclado(evento);
  expect(aperturas).toBe(2);
  expect(prevenidos).toBe(2);
});

test('clic derecho sin pointerup no puede ocultar el acceso; pausa no cambia su capa', async () => {
  // Regresión estructural: se retiró el mecanismo completo, no otro evento para repararlo.
  expect(entrada + orbeEntrada).not.toMatch(/pointerdown|pointerup|pointercancel|visibility\s*:|z-index\s*:\s*9\b|interactuando|MutationObserver|\.animate\(/);
  const ventana = await Bun.file(new URL('../../shell/Ventana.svelte', import.meta.url)).text();
  // El asistente quedó fuera del shell principal (commit 2b75ac90) hasta decidir dónde se coloca.
  expect(ventana).not.toMatch(/barra-inferior|escritorioBarra|\{@render mascota/);
  const barra = await Bun.file(new URL('../../shell/BarraEscritorio.svelte', import.meta.url)).text();
  expect(barra).toContain('<div class="centro-asistente">{@render mascota()}</div>');
  expect(orbeEntrada).toContain('min-height:48px');
  expect(orbeEntrada).toContain('data-panda-acceso');
  expect(orbeEntrada).toContain('aria-keyshortcuts="Control+Alt+P Meta+Alt+P"');
  expect(orbeEntrada).toContain('role="status" aria-live="polite">{etiquetaEstado}');
  const panda = await Bun.file(new URL('./Panda.svelte', import.meta.url)).text();
  expect(panda).not.toMatch(/animation\s*:|\.animate\(|requestAnimationFrame/);
});

test('ni foco ni visibilidad cancelan; solo cerrar desmonta y cancela la consulta', async () => {
  expect(chat).not.toMatch(/addEventListener\(|acomp[aá]nar|caminarAplicar|document\.hasFocus\(\).*turno/);
  expect(chat).toContain('vigente = false; cancelar();');
  const rust = await Bun.file(new URL('../../../../src-tauri/src/lib.rs', import.meta.url)).text();
  expect(rust).not.toContain('WindowEvent::Focused(false)');
});

test('el ciclo real distingue propuesta, aplicación, escritura y errores', () => {
  const expresion = chat.match(/const estado: Estado = \$derived\(([^\n]+)\);/)![1];
  const evaluar = new Function('error', 'comprobando', 'ocupado', 'aplicando', 'editando', 'mensaje', 'respuesta', 'aplicada', 'validandoSesion = false', `return ${expresion}`);
  expect(evaluar('', false, false, false, false, '', null, false)).toBe('reposo');
  expect(evaluar('', false, false, false, true, 'hola', null, false)).toBe('leyendo');
  expect(evaluar('', true, false, false, false, '', null, false)).toBe('comprobando');
  expect(evaluar('', false, true, false, false, '', null, false)).toBe('pensando');
  expect(evaluar('', false, true, false, false, '', null, false, true)).toBe('comprobando');
  expect(evaluar('', false, false, false, false, '', { acciones: [1] }, false)).toBe('esperando');
  expect(evaluar('', false, false, true, false, '', { acciones: [1] }, false)).toBe('ejecutando');
  expect(evaluar('', false, false, false, false, '', { acciones: [1] }, true)).toBe('listo');
  expect(evaluar('', false, false, false, false, '', { acciones: [] }, false)).toBe('listo');
  expect(evaluar('Sin sesión', false, false, false, false, '', null, false)).toBe('error');
  const texto = chat.match(/const etiqueta = \$derived\(([^\n]+)\);/)![1];
  const etiqueta = new Function('estado', 'respuesta', 'aplicada', 'accionActual', `const error = '', ocupado = false, aplicando = estado === 'ejecutando'; return ${texto}`);
  expect(etiqueta('leyendo', { acciones: [1] }, false, '')).toBe('Leyendo tu mensaje');
  expect(etiqueta('esperando', { acciones: [1] }, false, '')).toBe('Revisa la propuesta');
  expect(etiqueta('ejecutando', { acciones: [1] }, false, '1/1 · Abrir proyecto: Uno')).toBe('1/1 · Abrir proyecto: Uno');
  expect(etiqueta('listo', { acciones: [] }, false, '')).toBe('Respuesta lista');
  expect(etiqueta('listo', { acciones: [1] }, true, '')).toBe('Acciones aplicadas');
});

// El borde refleja actividad real y no usa un temporizador independiente del asistente.
test('resplandor solo durante actividad con el panel abierto, visible y enfocado', () => {
  for (const estado of ['leyendo', 'pensando', 'comprobando', 'ejecutando'] as const) {
    expect(mostrarResplandor(true, true, true, estado)).toBe(true);
    expect(mostrarResplandor(false, true, true, estado)).toBe(false);
    expect(mostrarResplandor(true, false, true, estado)).toBe(false);
    expect(mostrarResplandor(true, true, false, estado)).toBe(false);
  }
  for (const estado of ['reposo', 'esperando', 'listo', 'error'] as const)
    expect(mostrarResplandor(true, true, true, estado)).toBe(false);
});

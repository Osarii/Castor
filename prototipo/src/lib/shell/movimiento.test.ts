import { test, expect } from 'bun:test';
import { cubrirSalida, despuesDePintar } from './movimiento';

test('el contenido espera una pintura y se puede cancelar antes de cada cuadro', () => {
  const raf = globalThis.requestAnimationFrame, cancelar = globalThis.cancelAnimationFrame;
  const pendientes = new Map<number, FrameRequestCallback>();
  let id = 0, montadas = 0;
  globalThis.requestAnimationFrame = fn => { pendientes.set(++id, fn); return id; };
  globalThis.cancelAnimationFrame = id => { pendientes.delete(id); };
  const pintar = () => { const lote = [...pendientes.values()]; pendientes.clear(); lote.forEach(fn => fn(0)); };
  try {
    despuesDePintar(() => montadas++);
    expect(montadas).toBe(0); pintar(); expect(montadas).toBe(0); pintar(); expect(montadas).toBe(1);
    const antes = despuesDePintar(() => montadas++); antes(); pintar(); pintar(); expect(montadas).toBe(1);
    const despues = despuesDePintar(() => montadas++); pintar(); despues(); pintar(); expect(montadas).toBe(1);
  } finally { globalThis.requestAnimationFrame = raf; globalThis.cancelAnimationFrame = cancelar; }
});

test('la cobertura nativa solo existe durante la salida y una inversión invalida el cierre previo', async () => {
  let terminar!: () => void;
  const eventos = new Map<string, () => void>();
  const nodo = {
    dataset:{} as Record<string,string>,
    getAnimations:() => [{ finished:new Promise<void>(r => terminar = r) }],
    addEventListener:(nombre:string, f:() => void) => eventos.set(nombre,f),
    removeEventListener:(nombre:string) => eventos.delete(nombre),
  } as unknown as HTMLElement;
  const accion = cubrirSalida(nodo);
  expect(nodo.dataset.superpuesta).toBeUndefined();
  accion.update(false); await Bun.sleep(0);
  expect(nodo.dataset.superpuesta).toBe('');
  accion.update(true); terminar(); await Bun.sleep(0);
  expect(nodo.dataset.superpuesta).toBeUndefined();
  eventos.get('outrostart')!(); expect(nodo.dataset.superpuesta).toBe('');
  eventos.get('introstart')!(); expect(nodo.dataset.superpuesta).toBeUndefined();
  eventos.get('outrostart')!();
  eventos.get('outroend')!(); expect(nodo.dataset.superpuesta).toBeUndefined();
  eventos.get('outrostart')!(); accion.destroy();
  expect(nodo.dataset.superpuesta).toBeUndefined(); expect(eventos.size).toBe(0);
});

test('terminar o cancelar la salida cierra una vez y no oculta una ventana restaurada', async () => {
  const fuente = await Bun.file(new URL('./VentanaEscritorio.svelte', import.meta.url)).text();
  const cuerpo = fuente.match(/function finalizarSalida\(\) \{([\s\S]*?)\n  \}/)![1];
  const ejecutar = new Function('minimizada', 'estado', 'alCerrar', 'devolverFoco', 'terminarSalida', `
    let cerrando = estado, oculta = false, cierreFinalizado = false; const id = 'notas';
    function finalizarSalida() {${cuerpo}}
    finalizarSalida(); finalizarSalida(); return { cerrando, oculta };
  `);
  let cierres = 0, foco = 0;
  const liberadas: string[] = [];
  expect(ejecutar(false, true, () => cierres++, () => foco++, (id: string) => liberadas.push(id)))
    .toEqual({ cerrando:true, oculta:false });
  expect([cierres, foco]).toEqual([1, 1]);
  expect(ejecutar(true, false, () => {}, () => {}, (id: string) => liberadas.push(id)).oculta).toBe(true);
  expect(liberadas).toEqual(['notas', 'notas']);
  expect(ejecutar(false, false, () => {}, () => {}, () => {}).oculta).toBe(false);
});

test('minimizar una ventana oculta o sin animaciones finaliza la salida sin bloquear el mosaico', async () => {
  const fuente = await Bun.file(new URL('./VentanaEscritorio.svelte', import.meta.url)).text();
  const cuerpo = fuente.match(/function salidaInmediata\(\) \{([\s\S]*?)\n  \}/)![1];
  const evaluar = new Function('movimientoReducido', 'sinMovimiento', 'elemento', 'getComputedStyle', `
    function salidaInmediata() {${cuerpo}}
    return salidaInmediata();
  `);
  const nodo = (clases: string[]) => ({ classList: { contains: (c: string) => clases.includes(c) } });
  expect(evaluar(() => false, false, nodo(['inactiva-estrecha']), () => ({ display: 'flex', opacity: '1' }))).toBe(true);
  expect(evaluar(() => false, false, nodo([]), () => ({ display: 'none', opacity: '1' }))).toBe(true);
  expect(evaluar(() => false, false, nodo([]), () => ({ display: 'flex', opacity: '0' }))).toBe(true);
  expect(evaluar(() => false, false, nodo([]), () => ({ display: 'flex', opacity: '1' }))).toBe(false);
  expect(fuente).toContain('return esperarSalida(elemento, () => untrack(finalizarSalida));');
  expect(fuente).toContain('cancelarCierre = esperarSalida(elemento, finalizarSalida);');
});

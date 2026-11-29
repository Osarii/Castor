import { expect, test } from 'bun:test';
import { TAM, choca, libre, suelo, recorrido, junto, globo, puedeMover, siguientePostura, leerPreferencias, caminarAplicar, reaccionAnterior } from './paseo';

const limites = { x: 100, y: 80, width: 700, height: 500 };
const inicio = { x: 120, y: 500 }, fin = { x: 650, y: 500 };
const obstaculo = { x: 380, y: 400, width: 80, height: 180 };

test('recorre el suelo libre y rodea un obstáculo sin atravesarlo', () => {
  expect(recorrido(inicio, fin, limites, [])).toEqual([fin]);
  const ruta = recorrido(inicio, fin, limites, [obstaculo]);
  expect(ruta).not.toBeNull();
  let previo = inicio;
  for (const p of ruta!) {
    expect(libre(p, limites, [obstaculo])).toBe(true);
    expect(choca({ x: Math.min(previo.x, p.x), y: Math.min(previo.y, p.y), width: Math.abs(previo.x - p.x) + TAM, height: Math.abs(previo.y - p.y) + TAM }, obstaculo)).toBe(false);
    previo = p;
  }
  expect(previo).toEqual(fin);
});

test('rechaza destinos tapados, fuera del área y paredes sin paso', () => {
  expect(recorrido(inicio, { x: 0, y: 0 }, limites, [])).toBeNull();
  expect(recorrido(inicio, { x: 380, y: 480 }, limites, [obstaculo])).toBeNull();
  expect(recorrido(inicio, fin, limites, [{ ...obstaculo, y: 80, height: 500 }])).toBeNull();
});

test('cae al suelo más cercano libre, acota la posición guardada y detecta falta de espacio', () => {
  expect(suelo(-900, limites, [])).toEqual({ x: 100, y: 500 });
  expect(suelo(9000, limites, [])).toEqual({ x: 720, y: 500 });
  expect(libre(suelo(400, limites, [obstaculo])!, limites, [obstaculo])).toBe(true);
  expect(suelo(120, limites, [{ x: 100, y: 500, width: 700, height: 80 }])).toBeNull();
  expect(suelo(120, { ...limites, width: 79 }, [])).toBeNull();
});

test('señala controles desde el borde del área sin taparlos ni salir de la ventana', () => {
  const control = { x: 30, y: 20, width: 40, height: 30 };
  const p = junto(control, inicio, limites, [control]);
  expect(p).toBeDefined();
  expect(libre(p!, limites, [control])).toBe(true);
  for (const p of [inicio, fin, { x: 700, y: 100 }]) {
    const g = globo(p, 410, 400, limites);
    expect(g.x).toBeGreaterThanOrEqual(limites.x);
    expect(g.y).toBeGreaterThanOrEqual(limites.y);
    expect(g.x + 410).toBeLessThanOrEqual(800);
    expect(g.y + 400).toBeLessThanOrEqual(580);
  }
});

test('solo pasea con la app visible, enfocada y sin interacción ni movimiento reducido', () => {
  const c = { visible: true, foco: true, oculto: false, reducido: false, escribiendo: false, modal: false, abierto: false, arrastrando: false, pasear: true };
  expect(puedeMover(c)).toBe(true);
  for (const clave of Object.keys(c) as (keyof typeof c)[]) expect(puedeMover({ ...c, [clave]: !c[clave] })).toBe(false);
  expect([0, 1, 2, 3, 4].map(siguientePostura)).toEqual(['sentado', 'dormido', 'sentado', 'saludando', 'sentado']);
});

test('preferencias locales inválidas no introducen posiciones ni valores extraños', () => {
  for (const valor of [null, '{', 'null', '[]']) expect(leerPreferencias(valor)).toEqual({ pasear: true, reacciones: true, oculto: false, x: 280 });
  expect(leerPreferencias('{"x":-45,"pasear":false,"reacciones":false,"oculto":true}')).toEqual({ x: 0, pasear: false, reacciones: false, oculto: true });
  expect(leerPreferencias('{"x":1e999}').x).toBe(280);
});

test('camina y señala antes de cada acción, también con aplicación directa', async () => {
  const eventos: string[] = [];
  expect(await caminarAplicar([1, 2], async a => { eventos.push(`camina ${a}`, `señala ${a}`); return true; }, () => true, a => { eventos.push(`aplica ${a}`); })).toBe(true);
  expect(eventos).toEqual(['camina 1', 'señala 1', 'aplica 1', 'camina 2', 'señala 2', 'aplica 2']);
  const aplicadas: number[] = [];
  expect(await caminarAplicar([3], async () => true, () => true, a => { aplicadas.push(a); })).toBe(true);
  expect(aplicadas).toEqual([3]);
});

test('cancelar durante el recorrido, antes de empezar o entre acciones impide lo pendiente', async () => {
  const aplicadas: number[] = [];
  let vigente = true;
  let terminar!: (v: boolean) => void;
  const pendiente = caminarAplicar([1, 2], () => new Promise<boolean>(r => { terminar = r; }), () => vigente, a => { aplicadas.push(a); });
  vigente = false; terminar(true);
  expect(await pendiente).toBe(false);
  expect(aplicadas).toEqual([]);
  expect(await caminarAplicar([1], async () => { throw Error('No debe caminar'); }, () => false, () => {})).toBe(false);
  vigente = true;
  expect(await caminarAplicar([1, 2], async () => true, () => vigente, a => { aplicadas.push(a); vigente = false; })).toBe(false);
  expect(aplicadas).toEqual([1]);
  expect(await caminarAplicar([2], async () => false, () => true, a => { aplicadas.push(a); })).toBe(false);
  expect(aplicadas).toEqual([1]);
});

test('solo reacciona a estados cargados nuevos, sin repetir ni inventar hechos', () => {
  const anteriores = new Map<string, string>();
  const h = { id: 'fase', proyecto: 'p', titulo: 'Pruebas reales', estado: 'en_curso' };
  expect(reaccionAnterior(anteriores, [])).toBeUndefined();
  expect(reaccionAnterior(anteriores, [h])).toBeUndefined();
  const fin = { ...h, estado: 'verificada' };
  expect(reaccionAnterior(anteriores, [fin])).toEqual(fin);
  expect(reaccionAnterior(anteriores, [fin])).toBeUndefined();
  expect(reaccionAnterior(anteriores, [{ ...h, estado: 'fallida' }])?.estado).toBe('fallida');
  expect(reaccionAnterior(anteriores, [{ ...h, estado: 'necesita' }])?.estado).toBe('necesita');
  reaccionAnterior(anteriores, []);
  expect(anteriores.size).toBe(0);
});

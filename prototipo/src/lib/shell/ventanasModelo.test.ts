import { test, expect } from 'bun:test';
import { colocarVentana, limitarVentana, leerVentana, guardarVentana, olvidarVentanas, mosaico, leerTrabajo, guardarTrabajo } from './ventanasModelo';

test('las ventanas conservan su cabecera y controles dentro de un escritorio más pequeño', () => {
  const r = limitarVentana({ x:1200, y:-30, ancho:800, alto:900 }, { ancho:390, alto:560 });
  expect(r).toEqual({ x:0, y:0, ancho:390, alto:560 });
});
test('mover y reducir no permite perder la ventana fuera de los límites', () => {
  expect(limitarVentana({ x:-12, y:900, ancho:30, alto:40 }, { ancho:1000, alto:700 }))
    .toEqual({ x:0, y:460, ancho:320, alto:240 });
});
test('una superficie todavía no medida no produce dimensiones negativas', () => {
  expect(colocarVentana({ ancho:0, alto:0 }, 4)).toEqual({ x:0, y:0, ancho:0, alto:0 });
});
test('recuerda posiciones válidas y organizar elimina la distribución guardada', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  const datos = new Map<string, string>();
  Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:(k:string) => datos.get(k) ?? null, setItem:(k:string,v:string) => datos.set(k,v), removeItem:(k:string) => datos.delete(k) } });
  try {
    const rect = { x:20, y:30, ancho:500, alto:400 };
    guardarVentana('principal', rect);
    expect(leerVentana('principal')).toEqual(rect);
    datos.set('quimera:ventanas:v1', '{"principal":{"x":null,"y":3,"ancho":500,"alto":400}}');
    expect(leerVentana('principal')).toBeNull();
    olvidarVentanas();
    expect(leerVentana('principal')).toBeNull();
  } finally {
    if (previo) Object.defineProperty(globalThis, 'localStorage', previo);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});

test('mosaico reparte dos y cuatro ventanas sin solaparlas', () => {
  const area = { ancho:1200, alto:800 };
  const a = mosaico(area,2,0), b = mosaico(area,2,1);
  expect(a.ancho).toBeGreaterThanOrEqual(320);
  expect(a.x + a.ancho).toBeLessThan(b.x);
  expect(b.x + b.ancho).toBe(area.ancho);
  expect(mosaico({ ancho:900, alto:480 },4,3)).toEqual({ x:0,y:0,ancho:900,alto:480 });
  const c = mosaico(area,4,2);
  expect(c.y).toBeGreaterThan(a.y);
  expect(c.y + c.alto).toBe(area.alto);
  expect(mosaico({ ancho:390, alto:560 },4,3)).toEqual({ x:0,y:0,ancho:390,alto:560 });
});

test('la sesión valida destinos, duplicados, límite y almacenamiento dañado', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  let almacen = '';
  Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:() => almacen, setItem:(_k:string,v:string) => almacen=v } });
  try {
    const crear = (id:string, tarea:string | null) => ({ id, proyecto:'p', tarea, pestana:'fases', minimizada:false });
    const principal = crear('principal','t1');
    guardarTrabajo([principal,crear('trabajo-2','t2')]);
    expect(leerTrabajo()).toEqual([principal,crear('trabajo-2','t2')]);
    almacen = JSON.stringify([principal,crear('principal','t2'),crear('trabajo-duplicada','t1'),{ ...crear('trabajo-mala','t3'), pestana:'inválida' },...Array.from({length:6},(_,i) => crear(`trabajo-${i}`,`otra-${i}`))]);
    expect(leerTrabajo()).toHaveLength(4);
    expect(leerTrabajo().map(v => v.tarea)).toEqual(['t1','otra-0','otra-1','otra-2']);
    almacen = '{roto'; expect(leerTrabajo()).toEqual([]);
    almacen = 'null'; expect(leerTrabajo()).toEqual([]);
  } finally {
    if (previo) Object.defineProperty(globalThis, 'localStorage', previo); else Reflect.deleteProperty(globalThis,'localStorage');
  }
});

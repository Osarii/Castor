import { test, expect } from 'bun:test';
import { limitarVentana, guardarVentana, olvidarVentana, olvidarVentanas, mosaico, cabeMosaico, leerTrabajo, guardarTrabajo, repartirVentana } from './ventanasModelo';

test('el reparto sigue el área al plegar el árbol, agrandar y reducir el escritorio', () => {
  for (const cantidad of [1, 2, 4]) {
    let rect = mosaico({ ancho:1000, alto:700 }, cantidad, 0);
    for (const area of [{ ancho:1400, alto:900 }, { ancho:1800, alto:1100 }, { ancho:800, alto:600 }]) {
      rect = repartirVentana(rect, area, cantidad, 0, 1, null);
      expect(rect).toEqual(mosaico(area, cantidad, 0));
    }
  }
});

test('el ajuste manual se limita al área y caduca al reorganizar, no al enfocar', () => {
  const manual = { x:600, y:350, ancho:500, alto:400 };
  const grande = { ancho:1800, alto:1100 };
  expect(repartirVentana(manual, grande, 1, 0, 7, 7)).toEqual(manual);
  const reducido = repartirVentana(manual, { ancho:800, alto:600 }, 1, 0, 7, 7);
  expect(reducido).toEqual({ x:300, y:200, ancho:500, alto:400 });
  expect(repartirVentana(reducido, grande, 1, 0, 7, 7)).toEqual(reducido);
  for (const cantidad of [1, 2, 4]) {
    expect(repartirVentana(reducido, grande, cantidad, 0, 8, 7)).toEqual(mosaico(grande, cantidad, 0));
  }
});

test('las ventanas conservan su cabecera y controles dentro de un escritorio más pequeño', () => {
  const r = limitarVentana({ x:1200, y:-30, ancho:800, alto:900 }, { ancho:390, alto:560 });
  expect(r).toEqual({ x:0, y:0, ancho:390, alto:560 });
});
test('mover y reducir no permite perder la ventana fuera de los límites', () => {
  expect(limitarVentana({ x:-12, y:900, ancho:30, alto:40 }, { ancho:1000, alto:700 }))
    .toEqual({ x:0, y:460, ancho:320, alto:240 });
});
test('una superficie todavía no medida no produce dimensiones negativas', () => {
  expect(limitarVentana({ x: 10, y: 20, ancho: 510, alto: 400 }, { ancho:0, alto:0 })).toEqual({ x:0, y:0, ancho:0, alto:0 });
});
test('guarda, olvida una ventana y elimina la distribución guardada al organizar', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  const datos = new Map<string, string>();
  Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:(k:string) => datos.get(k) ?? null, setItem:(k:string,v:string) => datos.set(k,v), removeItem:(k:string) => datos.delete(k) } });
  try {
    const rect = { x:20, y:30, ancho:500, alto:400 };
    guardarVentana('principal', rect);
    expect(JSON.parse(datos.get('quimera:ventanas:v1') ?? '{}').principal).toEqual(rect);
    olvidarVentana('principal');
    expect(JSON.parse(datos.get('quimera:ventanas:v1') ?? '{}').principal).toBeUndefined();
    guardarVentana('principal', rect);
    olvidarVentanas();
    expect(datos.get('quimera:ventanas:v1')).toBeUndefined();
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

test('de una a seis ventanas llenan el área sin huecos de celdas, solapes ni desbordes', () => {
  for (const area of [{ancho:1600,alto:1000}, {ancho:652,alto:744}, {ancho:390,alto:900}, {ancho:1200,alto:480}, {ancho:0,alto:0}]) {
    for (let cantidad = 1; cantidad <= 6; cantidad++) {
      // En modo compacto el marco muestra únicamente la enfocada.
      const rects = Array.from({length:cabeMosaico(area,cantidad) ? cantidad : 1}, (_,i) => mosaico(area,cantidad,i));
      for (const [i,r] of rects.entries()) {
        expect(r.x).toBeGreaterThanOrEqual(0); expect(r.y).toBeGreaterThanOrEqual(0);
        expect(r.x+r.ancho).toBeLessThanOrEqual(area.ancho);
        expect(r.y+r.alto).toBeLessThanOrEqual(area.alto);
        for (const otro of rects.slice(i+1)) {
          expect(r.x+r.ancho <= otro.x || otro.x+otro.ancho <= r.x || r.y+r.alto <= otro.y || otro.y+otro.alto <= r.y).toBe(true);
        }
      }
      expect(Math.max(...rects.map(r => r.x+r.ancho))).toBe(area.ancho);
      expect(Math.max(...rects.map(r => r.y+r.alto))).toBe(area.alto);
    }
  }
  expect(mosaico({ancho:1200,alto:800},3,2).ancho).toBe(1200);
  expect(mosaico({ancho:1200,alto:1000},5,4).ancho).toBe(1200);
  expect(cabeMosaico({ancho:651,alto:1000},2)).toBe(false);
  expect(cabeMosaico({ancho:652,alto:492},4)).toBe(true);
});

test('las ventanas vacías también se guardan sin confundirlas con tareas duplicadas', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis,'localStorage');
  let almacen = '';
  Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{getItem:() => almacen,setItem:(_k:string,v:string) => almacen=v}});
  try {
    const ventanas = ['principal','trabajo-vacia'].map(id => ({id,proyecto:null,tarea:null,pestana:'lienzo',minimizada:false}));
    guardarTrabajo(ventanas);
    expect(leerTrabajo()).toEqual(ventanas);
  } finally { if (previo) Object.defineProperty(globalThis,'localStorage',previo); else Reflect.deleteProperty(globalThis,'localStorage'); }
});

test('cinco ventanas en un área ancha y baja usan tres columnas en lugar de mostrar solo una', () => {
  const area = { ancho:1200, alto:640 };
  const rects = Array.from({ length:5 }, (_, i) => mosaico(area, 5, i));
  expect(cabeMosaico(area, 5)).toBe(true);
  expect(new Set(rects.map(r => r.x)).size).toBeGreaterThanOrEqual(3);
  for (const r of rects) { expect(r.ancho).toBeGreaterThanOrEqual(320); expect(r.alto).toBeGreaterThanOrEqual(240); expect(r.y + r.alto).toBeLessThanOrEqual(area.alto); }
});

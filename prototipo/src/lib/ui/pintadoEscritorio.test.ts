import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import { cuadrosOrbe } from './orbe/cuadrosOrbe';
import { lienzoVisible } from './movimiento/lienzoVisible';
import { agruparLecturasObjetivos } from '$lib/estado/objetivosListaModelo';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';

function relojFalso() {
  const originales = new Map<string, PropertyDescriptor | undefined>();
  function sustituir(clave: string, valor: unknown) {
    originales.set(clave, Object.getOwnPropertyDescriptor(globalThis, clave));
    Object.defineProperty(globalThis, clave, { value: valor, configurable: true, writable: true });
  }
  let id = 0;
  const pendientes = new Map<number, FrameRequestCallback>();
  sustituir('requestAnimationFrame', (fn: FrameRequestCallback) => { pendientes.set(++id, fn); return id; });
  sustituir('cancelAnimationFrame', (id: number) => pendientes.delete(id));
  return {
    sustituir,
    get pendientes() { return pendientes.size; },
    cuadro(ahora: number) {
      const callbacks = [...pendientes.values()];
      pendientes.clear();
      callbacks.forEach(fn => fn(ahora));
    },
    restaurar() {
      for (const [clave, original] of originales) {
        if (original) Object.defineProperty(globalThis, clave, original);
        else Reflect.deleteProperty(globalThis, clave);
      }
    },
  };
}

test('el orbe pinta a un máximo de 60 cuadros por segundo y queda estático en reducido', () => {
  const pinturas: { ahora: number; quieto: boolean }[] = [];
  const cuadros = cuadrosOrbe(Infinity, (ahora, quieto) => pinturas.push({ ahora, quieto }));
  for (let i = 0; i < 120; i++) cuadros.cuadro(i * 1000 / 120, false);
  expect(pinturas.length).toBeGreaterThanOrEqual(55);
  expect(pinturas.length).toBeLessThanOrEqual(60);
  expect(pinturas.every((p, i) => !i || p.ahora - pinturas[i - 1].ahora >= 1000 / 60 - 0.5)).toBe(true);

  expect(cuadros.cuadro(1100, true)).toBe(false);
  cuadros.invalidar();
  expect(cuadros.cuadro(1200, true)).toBe(false);
  expect(pinturas.at(-1)).toEqual({ ahora: 1200, quieto: true });
  const total = pinturas.length;
  for (let ahora = 1300; ahora <= 1500; ahora += 50) expect(cuadros.cuadro(ahora, true)).toBe(false);
  expect(pinturas).toHaveLength(total);
});

test('el lienzo detiene el reloj fuera de pantalla, oculto y sin foco y lo retoma al volver', () => {
  const reloj = relojFalso();
  let enfocado = true, ventanaInactiva = false;
  const doc = Object.assign(new EventTarget(), {
    hidden: false, hasFocus: () => enfocado, documentElement: { hasAttribute: () => ventanaInactiva },
  });
  const ventana = new EventTarget();
  let interseccion!: (entradas: { isIntersecting: boolean }[]) => void;
  let focoNativo!: () => void;
  reloj.sustituir('document', doc);
  reloj.sustituir('window', ventana);
  reloj.sustituir('IntersectionObserver', class {
    constructor(callback: typeof interseccion) { interseccion = callback; }
    observe() {}
    disconnect() {}
  });
  reloj.sustituir('MutationObserver', class {
    constructor(callback: typeof focoNativo) { focoNativo = callback; }
    observe() {}
    disconnect() {}
  });
  const cuadros: number[] = [];
  const lienzo = lienzoVisible({} as Element, ahora => { cuadros.push(ahora); return true; }, true);
  try {
    lienzo.pedir();
    expect(reloj.pendientes).toBe(0);
    interseccion([{ isIntersecting: true }]);
    reloj.cuadro(0);
    interseccion([{ isIntersecting: false }]);
    reloj.cuadro(50);
    interseccion([{ isIntersecting: true }]);
    doc.hidden = true;
    doc.dispatchEvent(new Event('visibilitychange'));
    reloj.cuadro(100);
    doc.hidden = false;
    doc.dispatchEvent(new Event('visibilitychange'));
    enfocado = false;
    ventana.dispatchEvent(new Event('blur'));
    reloj.cuadro(150);
    enfocado = true;
    ventana.dispatchEvent(new Event('focus'));
    ventanaInactiva = true;
    focoNativo();
    reloj.cuadro(200);
    expect(cuadros).toEqual([0]);
    expect(reloj.pendientes).toBe(0);
    ventanaInactiva = false;
    focoNativo();
    reloj.cuadro(250);
    expect(cuadros).toEqual([0, 250]);
    lienzo.destruir();
    expect(reloj.pendientes).toBe(0);
  } finally {
    reloj.restaurar();
  }
});

test('las ráfagas aplican solo la última lectura por cuadro y una lectura manual cancela la pendiente', () => {
  const reloj = relojFalso();
  const publicados: string[] = [];
  const lote = agruparLecturasObjetivos(lectura => publicados.push(lectura[0].id));
  const lectura = (id: string) => [{ id } as ObjetivoPersistente];
  try {
    lote.recibir(lectura('primera'));
    lote.recibir(lectura('segunda'));
    expect(reloj.pendientes).toBe(1);
    expect(publicados).toEqual([]);
    reloj.cuadro(16);
    expect(publicados).toEqual(['segunda']);
    lote.recibir(lectura('pendiente'));
    lote.recibir(lectura('manual'), true);
    reloj.cuadro(32);
    expect(publicados).toEqual(['segunda', 'manual']);
  } finally {
    reloj.restaurar();
  }
});

const leer = (ruta: string) => Bun.file(new URL(ruta, import.meta.url)).text();

test('el orbe monta un solo canvas y las listas de avisos y fases tienen claves estables', async () => {
  const [orbe, detalle, fases] = await Promise.all([
    leer('./orbe/Orbe.svelte'), leer('../modulos/persistente/DetalleObjetivo.svelte'),
    leer('../modulos/persistente/FasesResumen.svelte'),
  ]);
  expect(orbe.match(/<canvas\b/g)).toHaveLength(1);
  expect(orbe).not.toMatch(/willReadFrequently|drawImage|getImageData|createElement\(['"]canvas/);
  expect(detalle).toMatch(/\{#each avisosMotor as av \(av\)\}/);
  expect(fases).toMatch(/\{#each avisosUnicos as aviso \(aviso\)\}/);
  expect(fases).toMatch(/\{#each objetivo\.tareas as tarea, i \(tarea\.id\)\}/);
});

test('las regiones del escritorio no fuerzan capas ni contienen animaciones infinitas', async () => {
  const rutas = [
    '../../app.css', './base.css', './vistaEscritorio.css', './DiffPrompt.svelte',
    '../shell/ListaFuentes.svelte', '../shell/BarraEstado.svelte', '../shell/Principal.svelte', '../modulos/proyecto/Proyecto.svelte',
    '../modulos/persistente/FasesResumen.svelte', '../modulos/persistente/LineaTiempoTraza.svelte',
  ];
  const regiones = /\.(?:fuentes|fila|destino|barra|controles-vista|estado|inspector|barra-tarea|cabecera|fases|resumen-fases|cuerpo|traza|barra-panel|seleccion-suave)(?![\w-])/;
  for (const ruta of rutas) {
    const fuente = await leer(ruta);
    const css = parse(ruta.endsWith('.css') ? `<style>${fuente}</style>` : fuente, { modern: true }).css;
    const reglas = css?.content.styles ?? '';
    expect(reglas, ruta).not.toMatch(/translateZ\(|\bwill-change\s*:/i);
    for (const [, selector, propiedades] of reglas.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
      if (regiones.test(selector)) expect(propiedades, ruta + selector).not.toMatch(/isolation\s*:|animation[^;]*\binfinite\b/);
    }
  }
});

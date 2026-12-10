import { describe, expect, test } from 'bun:test';
import type { CapaStack } from '$lib/servicios/vistaFases';
import {
  CATALOGO_STACK,
  combinarFrontend,
  normalizarStackDelModelo,
  normalizarTecnologiaRecomendada,
  opcionesStack,
  separarFrontend,
} from './catalogoStack';
import { CAPAS_STACK, detectarConflictosStack, elegirOpcionStack, stackParaEnvio } from './recomendacionesProyectoModelo';

describe('selector de stack del pedido', () => {
  test('cubre las capas válidas y ofrece animación como complemento de frontend', () => {
    expect(Object.keys(CATALOGO_STACK).sort()).toEqual([...CAPAS_STACK, 'animacion'].sort());
    for (const opciones of Object.values(CATALOGO_STACK)) {
      expect(opciones.length).toBeGreaterThan(0);
      expect(new Set(opciones.map(o => o.nombre)).size).toBe(opciones.length);
      expect(opciones.every(o => o.nombre && o.descripcion)).toBe(true);
    }
    expect(CATALOGO_STACK.animacion.map(o => o.nombre)).toEqual(['Motion', 'GSAP', 'solo CSS']);
    expect(CATALOGO_STACK.pruebas.map(o => o.nombre)).toEqual([
      'Bun test', 'Pytest', 'Python unittest', 'Cargo test', 'Go test',
    ]);
    expect(normalizarStackDelModelo([
      { capa: 'pruebas', tecnologia: 'Playwright con Bun', motivo: 'Pruebas de interfaz' },
    ])).toEqual([]);
  });

  test('normaliza variantes conocidas sin confundir el framework con su base', () => {
    expect(normalizarTecnologiaRecomendada('frontend', 'React 18 + Vite')).toBe('React + Vite + TypeScript');
    expect(normalizarTecnologiaRecomendada('frontend', 'Next.js + React')).toBe('Next.js');
    expect(normalizarTecnologiaRecomendada('frontend', 'Svelte Kit + Svelte 5')).toBe('SvelteKit');
    expect(normalizarTecnologiaRecomendada('frontend', 'HTML/CSS')).toBe('HTML + CSS + JavaScript (sin framework)');
    expect(normalizarTecnologiaRecomendada('frontend', 'Svelte 5 con GSAP 3')).toBe('Svelte 5 + Vite + GSAP');
    expect(normalizarTecnologiaRecomendada('frontend', 'React Native + Expo')).toBe('React Native + Expo');
    expect(normalizarTecnologiaRecomendada('base_de_datos', 'Postgres administrado por Supabase')).toBe('Supabase (PostgreSQL)');
    expect(normalizarTecnologiaRecomendada('pruebas', 'python3 -m unittest')).toBe('Python unittest');
  });

  test('mantiene recomendaciones desconocidas elegibles con su motivo', () => {
    const desconocida: CapaStack = { capa: 'frontend', tecnologia: 'Preact + Vite', motivo: 'Tamaño reducido' };
    expect(normalizarStackDelModelo([desconocida])).toEqual([desconocida]);
    expect(opcionesStack('frontend', 'Next.js', { valor: desconocida.tecnologia, motivo: desconocida.motivo })[0])
      .toMatchObject({
        nombre: 'Recomendado por la IA: Preact + Vite',
        valor: 'Preact + Vite',
        recomendada: true,
        motivo: 'Tamaño reducido',
      });
    expect(opcionesStack('frontend', 'Next.js', { valor: 'Next.js', motivo: 'SSR' })
      .find(o => o.valor === 'Next.js')).toMatchObject({ recomendada: true, motivo: 'SSR' });
  });

  test('mantiene la tecnología escrita en el borrador como opción extra', () => {
    const guardada: CapaStack = { capa: 'frontend', tecnologia: 'Svelte 5', motivo: 'Borrador' };
    const opcion = opcionesStack(guardada.capa, guardada.tecnologia)[0];
    expect(opcion).toMatchObject({ valor: 'Svelte 5', nombre: 'Svelte 5' });
    expect(stackParaEnvio([guardada])).toEqual([guardada]);
  });

  test('cambia la tecnología enviada y conserva el complemento del encargo 43', () => {
    const recomendado = normalizarStackDelModelo([
      { capa: 'frontend', tecnologia: 'React 18 + Vite + Motion', motivo: 'Transiciones del pedido' },
    ])[0];
    expect(recomendado.tecnologia).toBe('React + Vite + TypeScript + Motion');
    expect(detectarConflictosStack([recomendado], [
      { capa: 'frontend', tecnologia: 'Svelte + TypeScript', evidencia: 'package.json' },
    ])[0].conflicto).toBe(true);
    const actual = separarFrontend(recomendado.tecnologia);
    const opcion = opcionesStack('frontend', actual.base).find(o => o.valor === 'Astro')!;
    const elegido = elegirOpcionStack(
      [recomendado], recomendado, combinarFrontend(opcion.valor, actual.animacion), opcion.descripcion, recomendado,
    );
    expect(stackParaEnvio(elegido)).toEqual([
      { capa: 'frontend', tecnologia: 'Astro + Motion', motivo: opcion.descripcion },
    ]);
    const animacion = opcionesStack('animacion', 'Motion').find(o => o.valor === 'GSAP')!;
    const conGsap = elegirOpcionStack(
      elegido, elegido[0], combinarFrontend(opcion.valor, animacion.valor), animacion.descripcion, recomendado,
    );
    expect(stackParaEnvio(conGsap)[0].tecnologia).toBe('Astro + GSAP');
    expect(stackParaEnvio(elegirOpcionStack(
      conGsap, conGsap[0], recomendado.tecnologia, '', recomendado,
    ))).toEqual([recomendado]);
  });

  test('la sección usa el selector de lista sin campos de texto', async () => {
    const [recomendaciones, stack, selector] = await Promise.all(
      ['RecomendacionesProyecto.svelte', 'StackProyecto.svelte', 'SelectorStack.svelte']
        .map(nombre => Bun.file(new URL(nombre, import.meta.url)).text()),
    );
    expect(recomendaciones).toContain('<StackProyecto');
    expect(stack).toContain('<SelectorStack');
    expect(selector).toContain('role="listbox"');
    expect(selector).toContain('role="option"');
    expect(stack + selector).not.toMatch(/<input\b/i);
  });
});

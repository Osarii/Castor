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
    expect(CATALOGO_STACK.animacion.map(o => o.nombre)).toEqual(['Motor propio', 'Motion', 'GSAP', 'solo CSS']);
    expect(CATALOGO_STACK.pruebas.map(o => o.nombre)).toEqual([
      'Bun test',
      'Pytest',
      'Python unittest',
      'Cargo test',
      'Go test',
      'JUnit',
      'xUnit (.NET)',
      'Flutter test',
      'XCTest',
      'PHPUnit',
      'RSpec',
      'Vitest',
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
    expect(normalizarTecnologiaRecomendada('frontend', 'Tauri 2 + Svelte 5 + motor propio')).toBe('Tauri (interfaz web + Rust) + Motor propio');
    expect(normalizarTecnologiaRecomendada('frontend', 'React Native + Expo')).toBe('React Native con Expo');
    expect(normalizarTecnologiaRecomendada('frontend', 'React Native')).toBe('React Native con Expo');
    expect(normalizarTecnologiaRecomendada('frontend', 'Tauri 2 + Svelte 5')).toBe('Tauri (interfaz web + Rust)');
    expect(normalizarTecnologiaRecomendada('frontend', 'Electron + React')).toBe('Electron');
    expect(normalizarTecnologiaRecomendada('frontend', 'Flutter 3')).toBe('Flutter (Dart)');
    expect(normalizarTecnologiaRecomendada('frontend', 'SwiftUI para macOS')).toBe('SwiftUI (Apple)');
    expect(normalizarTecnologiaRecomendada('frontend', 'Kotlin con Jetpack Compose')).toBe('Kotlin + Jetpack Compose (Android)');
    expect(normalizarTecnologiaRecomendada('frontend', '.NET MAUI')).toBe('.NET MAUI (C#)');
    expect(normalizarTecnologiaRecomendada('frontend', 'WPF con C#')).toBe('WPF (.NET, Windows)');
    expect(normalizarTecnologiaRecomendada('frontend', 'Qt6 C++')).toBe('Qt (C++)');
    expect(normalizarTecnologiaRecomendada('frontend', 'Python + PySide6 (Qt)')).toBe('Python + PySide');
    expect(normalizarTecnologiaRecomendada('frontend', 'CLI en terminal')).toBe('Terminal (sin interfaz gráfica)');
    expect(normalizarTecnologiaRecomendada('backend', 'Go + Gin')).toBe('Go (net/http o Gin)');
    expect(normalizarTecnologiaRecomendada('backend', 'Spring Boot 3')).toBe('Java + Spring Boot');
    expect(normalizarTecnologiaRecomendada('backend', 'ASP.NET Core 9')).toBe('ASP.NET Core (C#)');
    expect(normalizarTecnologiaRecomendada('backend', 'Ruby on Rails 8')).toBe('Ruby on Rails');
    expect(normalizarTecnologiaRecomendada('backend', 'Laravel 11')).toBe('PHP + Laravel');
    expect(normalizarTecnologiaRecomendada('backend', 'Flask')).toBe('Python + Flask');
    expect(normalizarTecnologiaRecomendada('base_de_datos', 'Postgres administrado por Supabase')).toBe('Supabase (PostgreSQL)');
    expect(normalizarTecnologiaRecomendada('pruebas', 'python3 -m unittest')).toBe('Python unittest');
    expect(normalizarTecnologiaRecomendada('pruebas', 'JUnit 5')).toBe('JUnit');
    expect(normalizarTecnologiaRecomendada('pruebas', 'xUnit')).toBe('xUnit (.NET)');
    expect(normalizarTecnologiaRecomendada('pruebas', 'flutter test')).toBe('Flutter test');
    expect(normalizarTecnologiaRecomendada('pruebas', 'XCTest')).toBe('XCTest');
    expect(normalizarTecnologiaRecomendada('pruebas', 'PHPUnit')).toBe('PHPUnit');
    expect(normalizarTecnologiaRecomendada('pruebas', 'RSpec')).toBe('RSpec');
    expect(normalizarTecnologiaRecomendada('pruebas', 'Vitest')).toBe('Vitest');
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

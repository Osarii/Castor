import type { CapaStack, CapaStackNombre } from '$lib/servicios/vistaFases';

export interface OpcionStack {
  nombre: string;
  descripcion: string;
  alias?: RegExp;
}

export const CATALOGO_STACK: Record<CapaStackNombre | 'animacion', readonly OpcionStack[]> = {
  frontend: [
    { nombre: 'React + Vite + TypeScript', descripcion: 'Interfaces con React, compilación rápida y tipos.', alias: /\breact\b(?![ -]native\b)/i },
    { nombre: 'Next.js', descripcion: 'React con rutas y renderizado en servidor.', alias: /\bnext(?:[. ]?js)?\b/i },
    { nombre: 'Svelte 5 + Vite', descripcion: 'Componentes compilados con un entorno de desarrollo ligero.', alias: /\bsvelte\b/i },
    { nombre: 'SvelteKit', descripcion: 'Svelte con rutas y renderizado en servidor.', alias: /\bsvelte[ -]?kit\b/i },
    { nombre: 'Vue 3 + Vite', descripcion: 'Interfaces reactivas con Vue y compilación rápida.', alias: /\bvue(?:js)?\b/i },
    { nombre: 'Astro', descripcion: 'Páginas de contenido con componentes interactivos donde hagan falta.', alias: /\bastro\b/i },
    { nombre: 'HTML + CSS + JavaScript (sin framework)', descripcion: 'Páginas con las herramientas estándar de la web.', alias: /^(?:html5?\b|css3?$|(?:javascript|js)(?: puro)?$|vanilla\b|sin framework$)/i },
    { nombre: 'Tauri (interfaz web + Rust)', descripcion: 'Apps de escritorio ligeras con interfaz web y núcleo en Rust.', alias: /\btauri\b/i },
    { nombre: 'Electron', descripcion: 'Apps de escritorio multiplataforma con tecnologías web y Chromium.', alias: /\belectron\b/i },
    { nombre: 'Flutter (Dart)', descripcion: 'Apps multiplataforma para móvil, escritorio y web con Dart.', alias: /\bflutter\b/i },
    { nombre: 'React Native con Expo', descripcion: 'Apps móviles con React Native y herramientas de Expo.', alias: /\breact[ -]native\b|\bexpo\b/i },
    { nombre: 'SwiftUI (Apple)', descripcion: 'Interfaces nativas en Swift para macOS, iOS y dispositivos Apple.', alias: /\bswift\s?ui\b/i },
    { nombre: 'Kotlin + Jetpack Compose (Android)', descripcion: 'Interfaces nativas de Android en Kotlin con Jetpack Compose.', alias: /\bjetpack\s+compose\b|\bcompose\b.*\bkotlin\b|\bkotlin\b.*\bcompose\b/i },
    { nombre: '.NET MAUI (C#)', descripcion: 'Apps multiplataforma en C# y .NET para móvil y escritorio.', alias: /(?:\.net\s+)?\bmaui\b/i },
    { nombre: 'WPF (.NET, Windows)', descripcion: 'Apps de escritorio para Windows con .NET y XAML.', alias: /\bwpf\b/i },
    { nombre: 'Qt (C++)', descripcion: 'Apps de escritorio nativas en C++ con el framework Qt.', alias: /\bqt[56]?\b/i },
    { nombre: 'Python + PySide', descripcion: 'Apps de escritorio en Python sobre Qt con PySide.', alias: /\bpyside[26]?\b|\bpyqt[56]?\b/i },
    { nombre: 'Terminal (sin interfaz gráfica)', descripcion: 'Aplicación de línea de comandos sin ventanas ni interfaz gráfica.', alias: /^(?:terminal|cli|consola|sin interfaz(?:\s+gr[áa]fica)?)\b/i },
  ],
  animacion: [
    { nombre: 'Motor propio', descripcion: 'Motor de animación hecho dentro del proyecto, sin bibliotecas externas.' },
    { nombre: 'Motion', descripcion: 'Transiciones, gestos y animaciones de interfaz.' },
    { nombre: 'GSAP', descripcion: 'Control de secuencias y animaciones complejas.' },
    { nombre: 'solo CSS', descripcion: 'Transiciones y animaciones con las funciones de CSS.' },
  ],
  backend: [
    { nombre: 'Sin backend', descripcion: 'El proyecto funciona sin un servidor propio.', alias: /^(?:sin (?:backend|servidor)|ninguno)\b/i },
    { nombre: 'Bun + Hono', descripcion: 'API ligera en TypeScript sobre Bun.', alias: /\bhono\b/i },
    { nombre: 'FastAPI (Python)', descripcion: 'API en Python con validación de datos.', alias: /\bfastapi\b/i },
    { nombre: 'Django', descripcion: 'Framework de Python con administración y acceso a datos.', alias: /\bdjango\b/i },
    { nombre: 'Express', descripcion: 'Framework ligero de JavaScript para rutas y middleware.', alias: /\bexpress(?:js)?\b/i },
    { nombre: 'Rust + Axum', descripcion: 'API en Rust con soporte asíncrono.', alias: /\baxum\b|^rust$/i },
    { nombre: 'Supabase', descripcion: 'Servicio con autenticación, almacenamiento y API de datos.', alias: /\bsupabase\b/i },
    { nombre: 'Go (net/http o Gin)', descripcion: 'Servicios y API rápidas compiladas en Go.', alias: /\bgin\b|\bnet\/http\b|\bgolang\b|^go(?:\s|$|\()/i },
    { nombre: 'Java + Spring Boot', descripcion: 'Servicios empresariales y API en Java con Spring Boot.', alias: /\bspring(?:\s+boot)?\b/i },
    { nombre: 'ASP.NET Core (C#)', descripcion: 'Servicios web y API de alto rendimiento en C# y .NET.', alias: /\basp\.?net(?:\s+core)?\b/i },
    { nombre: 'Ruby on Rails', descripcion: 'Framework completo en Ruby para aplicaciones web y API.', alias: /\b(?:ruby on )?rails\b/i },
    { nombre: 'PHP + Laravel', descripcion: 'Framework en PHP para API y aplicaciones con servidor.', alias: /\blaravel\b/i },
    { nombre: 'Python + Flask', descripcion: 'Microframework ligero de Python para servicios web y API.', alias: /\bflask\b/i },
  ],
  base_de_datos: [
    { nombre: 'Sin base de datos', descripcion: 'El proyecto funciona sin una base de datos.', alias: /^(?:sin (?:base de datos|bd)|ninguna)\b/i },
    { nombre: 'SQLite', descripcion: 'Base de datos local en un archivo.', alias: /\bsqlite3?\b/i },
    { nombre: 'PostgreSQL', descripcion: 'Base de datos relacional para consultas y transacciones.', alias: /\bpostgres(?:ql)?\b/i },
    { nombre: 'Supabase (PostgreSQL)', descripcion: 'PostgreSQL administrado por Supabase.', alias: /\bsupabase\b/i },
    { nombre: 'MySQL', descripcion: 'Base de datos relacional para aplicaciones con servidor.', alias: /\bmysql\b/i },
  ],
  pruebas: [
    { nombre: 'Bun test', descripcion: 'Pruebas locales de JavaScript y TypeScript.', alias: /\bbun\b/i },
    { nombre: 'Pytest', descripcion: 'Pruebas locales de Python con fixtures.', alias: /\bpytest\b/i },
    { nombre: 'Python unittest', descripcion: 'Pruebas locales con la biblioteca estándar de Python.', alias: /\bunittest\b/i },
    { nombre: 'Cargo test', descripcion: 'Pruebas locales de Rust con Cargo.', alias: /\bcargo(?:\s+test)?\b/i },
    { nombre: 'Go test', descripcion: 'Pruebas locales con las herramientas estándar de Go.', alias: /\bgo\s+test\b/i },
    { nombre: 'JUnit', descripcion: 'Pruebas unitarias y de integración para Java y Kotlin.', alias: /\bjunit\d*\b/i },
    { nombre: 'xUnit (.NET)', descripcion: 'Pruebas unitarias para proyectos en C# y .NET.', alias: /\bxunit\b/i },
    { nombre: 'Flutter test', descripcion: 'Pruebas unitarias y de widgets para aplicaciones Flutter.', alias: /\bflutter\s+test\b/i },
    { nombre: 'XCTest', descripcion: 'Pruebas unitarias y de interfaz para apps de Apple en Swift.', alias: /\bxctest\b/i },
    { nombre: 'PHPUnit', descripcion: 'Pruebas unitarias para aplicaciones en PHP.', alias: /\bphpunit\b/i },
    { nombre: 'RSpec', descripcion: 'Pruebas expresivas de comportamiento para proyectos en Ruby.', alias: /\brspec\b/i },
    { nombre: 'Vitest', descripcion: 'Pruebas rápidas para proyectos con Vite, JavaScript y TypeScript.', alias: /\bvitest\b/i },
  ],
  despliegue: [
    { nombre: 'Local (sin desplegar)', descripcion: 'El proyecto se ejecuta en tu equipo.', alias: /^(?:local|sin despliegue|sin desplegar)\b/i },
    { nombre: 'Vercel', descripcion: 'Alojamiento web con despliegues desde Git.', alias: /\bvercel\b/i },
    { nombre: 'Netlify', descripcion: 'Alojamiento web con compilación y vistas previas.', alias: /\bnetlify\b/i },
    { nombre: 'Docker', descripcion: 'Empaquetado y ejecución en contenedores.', alias: /\bdocker\b/i },
  ],
};

export function separarFrontend(tecnologia: string): { base: string; animacion: string } {
  // Estos sufijos incluyen los complementos que ya reconoce la revisión del pedido.
  const sufijo = tecnologia.match(/(?:\s*\+\s*|\s+(?:con|y|with|and)\s+)(motor propio|framer motion|motion|gsap|solo css|anime\.js|lottie|popmotion|velocity)(?:\s+v?\d+(?:\.\d+)*)?$/i);
  if (!sufijo) return { base: tecnologia, animacion: '' };
  const nombre = sufijo[1];
  const animacion = nombre.toLowerCase() === 'framer motion'
    ? 'Motion'
    : CATALOGO_STACK.animacion.find(o => o.nombre.toLowerCase() === nombre.toLowerCase())?.nombre ?? nombre;
  return { base: tecnologia.slice(0, sufijo.index), animacion };
}

export function combinarFrontend(base: string, animacion: string): string {
  return animacion ? `${base} + ${animacion}` : base;
}

export function normalizarTecnologiaRecomendada(capa: CapaStackNombre, tecnologia: string): string {
  const { base, animacion } = capa === 'frontend'
    ? separarFrontend(tecnologia)
    : { base: tecnologia, animacion: '' };
  const opciones = CATALOGO_STACK[capa];
  // Un framework más específico prevalece sobre la biblioteca o base que usa.
  const especifica = capa === 'frontend'
    ? [
      'Next.js',
      'SvelteKit',
      'Astro',
      'Tauri (interfaz web + Rust)',
      'Electron',
      'React Native con Expo',
      'Python + PySide',
    ]
    : capa === 'base_de_datos' ? ['Supabase (PostgreSQL)'] : [];
  const opcion = opciones.find(o => o.nombre.toLowerCase() === base.toLowerCase())
    ?? opciones.find(o => especifica.includes(o.nombre) && o.alias?.test(base))
    ?? opciones.find(o => o.alias?.test(base));
  return opcion ? combinarFrontend(opcion.nombre, animacion) : tecnologia;
}

export function normalizarStackDelModelo(stack: readonly CapaStack[]): CapaStack[] {
  return stack
    .filter(item => item.capa !== 'pruebas' || !/\b(?:playwright|puppeteer|selenium|cypress)\b/i.test(item.tecnologia))
    .map(item => ({
      ...item,
      tecnologia: normalizarTecnologiaRecomendada(item.capa, item.tecnologia),
    }));
}

export interface OpcionSelectorStack {
  valor: string;
  nombre: string;
  descripcion: string;
  recomendada?: boolean;
  motivo?: string;
}

export function opcionesStack(
  capa: CapaStackNombre | 'animacion',
  actual: string,
  recomendada?: { valor: string; motivo: string },
): OpcionSelectorStack[] {
  const opciones: OpcionSelectorStack[] = CATALOGO_STACK[capa].map(({ nombre, descripcion }) => ({
    valor: nombre, nombre, descripcion,
  }));
  if (capa === 'animacion') {
    opciones.unshift({ valor: '', nombre: 'Sin complemento', descripcion: 'Sin una herramienta de animación adicional.' });
  }
  if (recomendada && !opciones.some(o => o.valor === recomendada.valor)) {
    opciones.unshift({
      valor: recomendada.valor,
      nombre: `Recomendado por la IA: ${recomendada.valor}`,
      descripcion: '',
    });
  }
  if (actual && !opciones.some(o => o.valor === actual)) {
    opciones.unshift({ valor: actual, nombre: actual, descripcion: 'Tecnología guardada en el borrador.' });
  }
  return opciones.map(o => o.valor === recomendada?.valor
    ? { ...o, recomendada: true, motivo: recomendada.motivo }
    : o);
}

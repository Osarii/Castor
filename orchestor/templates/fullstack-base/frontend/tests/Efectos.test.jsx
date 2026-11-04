import { describe, it, expect } from 'vitest';
import { render, screen, fireEvent, act } from '@testing-library/react';
import React from 'react';
import { MemoryRouter } from 'react-router-dom';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  Contador,
  BordeLuz,
  TarjetaFoco,
  Aparecer,
  RejillaBento,
  TarjetaBento,
  ListaAnimada,
  Marquesina,
  FondoPatron,
  TextoBrillo,
  TextoDegradado,
} from '../src/components/efectos/index.js';
import PatronEfectos, { CATALOGO_PALETAS } from '../src/pages/patrones/PatronEfectos.jsx';
import { useContador } from '../src/components/graficos/useContador.js';
import { APP } from '../src/app/navegacion.js';

const dirActual = dirname(fileURLToPath(import.meta.url));
const dirEfectos = join(dirActual, '../src/components/efectos');
const rutaTokens = join(dirActual, '../src/styles/tokens.css');

function luminanciaRelativa(hex) {
  const limpio = hex.trim().replace('#', '');
  const valor = limpio.length === 3
    ? limpio.split('').map((c) => c + c).join('')
    : limpio;
  const num = Number.parseInt(valor, 16);
  const canales = [(num >> 16) & 255, (num >> 8) & 255, num & 255].map((canal) => {
    const s = canal / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * canales[0] + 0.7152 * canales[1] + 0.0722 * canales[2];
}

function razonContraste(hexA, hexB) {
  const l1 = luminanciaRelativa(hexA);
  const l2 = luminanciaRelativa(hexB);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

function extraerVariablesCss(bloque) {
  const vars = {};
  const regex = /(--[a-z0-9-]+)\s*:\s*([^;]+);/gi;
  let match = regex.exec(bloque);
  while (match) {
    vars[match[1]] = match[2].trim();
    match = regex.exec(bloque);
  }
  return vars;
}

describe('Style Pack efectos con utilidades de Tailwind (G26)', () => {
  it('1. Contador muestra el valor final de inmediato en jsdom, sus variantes data-tono y adorno aria-hidden', () => {
    const { container } = render(
      <Contador valor={1480} prefijo="₡" sufijo=" CRC" tono="acento" data-testid="mi-contador" />
    );
    const el = screen.getByTestId('mi-contador');
    expect(el.getAttribute('data-tono')).toBe('acento');
    expect(el.textContent).toContain('1');
    expect(el.textContent).toContain('480');
    expect(container.querySelector('.efecto-contador-pulso')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('2. BordeLuz renderiza contenedor con atributos data-* y haz de luz con aria-hidden', () => {
    const { container } = render(
      <BordeLuz velocidad="rapida" tono="exito" tamano="lg" data-testid="mi-borde">
        <span>Contenido protegido</span>
      </BordeLuz>
    );
    const el = screen.getByTestId('mi-borde');
    expect(el.getAttribute('data-velocidad')).toBe('rapida');
    expect(el.getAttribute('data-tono')).toBe('exito');
    expect(el.getAttribute('data-tamano')).toBe('lg');
    expect(screen.getByText('Contenido protegido')).toBeDefined();
    expect(container.querySelector('.efecto-borde-luz')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('3. TarjetaFoco renderiza contenido, actualiza data-zona y data-activo con el puntero y oculta el foco a lectores', () => {
    const { container } = render(
      <TarjetaFoco titulo="Indicador" subtitulo="Detalle" tono="apoyo" intensidad="alta" data-testid="mi-foco">
        <p>Cuerpo de tarjeta</p>
      </TarjetaFoco>
    );
    const tarjeta = screen.getByTestId('mi-foco');
    expect(tarjeta.getAttribute('data-tono')).toBe('apoyo');
    expect(tarjeta.getAttribute('data-intensidad')).toBe('alta');
    expect(tarjeta.getAttribute('data-activo')).toBe('false');
    expect(screen.getByText('Cuerpo de tarjeta')).toBeDefined();
    expect(container.querySelector('.efecto-tarjeta-foco-luz')?.getAttribute('aria-hidden')).toBe('true');

    tarjeta.getBoundingClientRect = () => ({ left: 0, top: 0, width: 300, height: 300 });
    fireEvent.mouseMove(tarjeta, { clientX: 260, clientY: 30 });
    expect(tarjeta.getAttribute('data-activo')).toBe('true');
    expect(tarjeta.getAttribute('data-zona')).toBe('noreste');

    fireEvent.mouseLeave(tarjeta);
    expect(tarjeta.getAttribute('data-activo')).toBe('false');
    expect(tarjeta.getAttribute('data-zona')).toBe('centro');
  });

  it('4. Aparecer deja el contenido visible de inmediato sin IntersectionObserver y aplica variantes data-*', () => {
    const { container } = render(
      <Aparecer direccion="izquierda" demora="2" duracion="lenta" data-testid="mi-aparecer">
        <p>Bloque inmediato</p>
      </Aparecer>
    );
    const el = screen.getByTestId('mi-aparecer');
    expect(el.getAttribute('data-visible')).toBe('true');
    expect(el.getAttribute('data-direccion')).toBe('izquierda');
    expect(el.getAttribute('data-demora')).toBe('2');
    expect(el.getAttribute('data-duracion')).toBe('lenta');
    expect(screen.getByText('Bloque inmediato')).toBeDefined();
    expect(container.querySelector('.efecto-aparecer-velo')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('5. RejillaBento y TarjetaBento aplican data-columnas, data-span, data-fila, data-tono y adorno aria-hidden', () => {
    const { container } = render(
      <RejillaBento columnas="4" data-testid="mi-bento">
        <TarjetaBento
          span="2"
          fila="2"
          tono="acento"
          insignia="Nuevo"
          titulo="Módulo principal"
          descripcion="Resumen ejecutivo"
          adorno={<span>Adorno</span>}
          data-testid="tarjeta-bento-1"
        >
          <span>Detalle interno</span>
        </TarjetaBento>
      </RejillaBento>
    );
    expect(screen.getByTestId('mi-bento').getAttribute('data-columnas')).toBe('4');
    const tarjeta = screen.getByTestId('tarjeta-bento-1');
    expect(tarjeta.getAttribute('data-span')).toBe('2');
    expect(tarjeta.getAttribute('data-fila')).toBe('2');
    expect(tarjeta.getAttribute('data-tono')).toBe('acento');
    expect(screen.getByText('Módulo principal')).toBeDefined();
    expect(container.querySelector('.efecto-bento-resplandor')?.getAttribute('aria-hidden')).toBe('true');
    expect(container.querySelector('.efecto-bento-adorno')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('6. ListaAnimada renderiza elementos con data-orden, data-tono y punto decorativo aria-hidden', () => {
    const { container, rerender } = render(
      <ListaAnimada
        velocidad="rapida"
        direccion="arriba"
        items={[
          { id: '1', titulo: 'Alerta crítica', descripcion: 'Servidor 1', meta: 'Ahora', tono: 'error' },
          { id: '2', titulo: 'Respaldo listo', descripcion: 'Base SQLite', meta: 'Hace 5m', tono: 'exito' },
        ]}
        data-testid="mi-lista"
      />
    );
    const lista = screen.getByTestId('mi-lista');
    expect(lista.getAttribute('data-velocidad')).toBe('rapida');
    const items = container.querySelectorAll('.efecto-lista-animada-item');
    expect(items).toHaveLength(2);
    expect(items[0].getAttribute('data-orden')).toBe('0');
    expect(items[0].getAttribute('data-tono')).toBe('error');
    expect(items[1].getAttribute('data-orden')).toBe('1');
    expect(items[0].querySelector('.efecto-lista-animada-punto')?.getAttribute('aria-hidden')).toBe('true');
    expect(screen.getByText('Alerta crítica')).toBeDefined();

    rerender(<ListaAnimada items={[]} vacio="Sin alertas activas" />);
    expect(screen.getByText('Sin alertas activas')).toBeDefined();
  });

  it('7. Marquesina muestra los elementos con variantes data-* y esfume aria-hidden', () => {
    const { container } = render(
      <Marquesina
        items={['Cartago', 'Alajuela']}
        velocidad="lenta"
        direccion="derecha"
        pausarAlPasar={false}
        data-testid="mi-marquesina"
      />
    );
    const el = screen.getByTestId('mi-marquesina');
    expect(el.getAttribute('data-velocidad')).toBe('lenta');
    expect(el.getAttribute('data-direccion')).toBe('derecha');
    expect(el.getAttribute('data-pausa')).toBe('false');
    expect(screen.getByText('Cartago')).toBeDefined();
    expect(screen.getByText('Alajuela')).toBeDefined();
    expect(container.querySelector('.efecto-marquesina-esfume')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('8. FondoPatron soporta variantes puntos, cuadricula y hexagonos con SVG aria-hidden', () => {
    const { container, rerender } = render(
      <FondoPatron variante="puntos" mascara="radial" tono="acento" densidad="alta" data-testid="mi-patron">
        <span>Contenido sobre puntos</span>
      </FondoPatron>
    );
    const el = screen.getByTestId('mi-patron');
    expect(el.getAttribute('data-variante')).toBe('puntos');
    expect(el.getAttribute('data-mascara')).toBe('radial');
    expect(el.getAttribute('data-densidad')).toBe('alta');
    expect(container.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
    expect(container.querySelector('circle')).not.toBeNull();
    expect(screen.getByText('Contenido sobre puntos')).toBeDefined();

    rerender(<FondoPatron variante="cuadricula" data-testid="mi-patron"><span>Cuadrícula</span></FondoPatron>);
    expect(screen.getByTestId('mi-patron').getAttribute('data-variante')).toBe('cuadricula');
    expect(container.querySelector('path')).not.toBeNull();

    rerender(<FondoPatron variante="hexagonos" data-testid="mi-patron"><span>Hexágonos</span></FondoPatron>);
    expect(screen.getByTestId('mi-patron').getAttribute('data-variante')).toBe('hexagonos');
    expect(container.querySelector('path')?.getAttribute('d')).toContain('M14 0');
  });

  it('9. TextoBrillo mantiene el texto real accesible y marca el destello con aria-hidden', () => {
    const { container } = render(
      <TextoBrillo velocidad="rapida" tono="acento" data-testid="mi-brillo">
        Versión verificada
      </TextoBrillo>
    );
    const el = screen.getByTestId('mi-brillo');
    expect(el.getAttribute('data-velocidad')).toBe('rapida');
    expect(el.getAttribute('data-tono')).toBe('acento');
    expect(screen.getByText('Versión verificada')).toBeDefined();
    expect(container.querySelector('.efecto-texto-brillo-destello')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('10. TextoDegradado mantiene el texto real accesible y marca el halo con aria-hidden', () => {
    const { container } = render(
      <TextoDegradado velocidad="lenta" variante="aurora" data-testid="mi-degradado">
        Tablero inteligente
      </TextoDegradado>
    );
    const el = screen.getByTestId('mi-degradado');
    expect(el.getAttribute('data-velocidad')).toBe('lenta');
    expect(el.getAttribute('data-variante')).toBe('aurora');
    expect(screen.getByText('Tablero inteligente')).toBeDefined();
    expect(container.querySelector('.efecto-texto-degradado-halo')?.getAttribute('aria-hidden')).toBe('true');
  });

  it('11. convención: ningún archivo en components/efectos/ usa style={{, dependencias ajenas a react ni colores fijos en clases', () => {
    const archivos = readdirSync(dirEfectos).filter((f) => f.endsWith('.jsx') || f.endsWith('.js'));
    expect(archivos.length).toBeGreaterThanOrEqual(11);

    const violaciones = [];
    const regexColorHexEnClase = /(?:bg|text|border|from|to|via)-\[#[0-9a-f]{3,8}\]/i;
    const regexColorPaletaFija = /(?:bg|text|border)-(?:indigo|blue|red|green|emerald|purple|violet|amber|yellow|slate|zinc|gray|neutral|stone)-\d{2,3}/;

    for (const nombre of archivos) {
      const contenido = readFileSync(join(dirEfectos, nombre), 'utf8');
      if (contenido.includes('style={{')) {
        violaciones.push(`${nombre}: contiene style={{ prohibido`);
      }
      if (!/^\/\/\s*Inspirado en Magic UI.*MIT/i.test(contenido)) {
        violaciones.push(`${nombre}: falta comentario inicial de atribución MIT a Magic UI`);
      }
      if (regexColorHexEnClase.test(contenido)) {
        violaciones.push(`${nombre}: contiene clase con color fijo hex (usa tokens de la plantilla)`);
      }
      if (regexColorPaletaFija.test(contenido)) {
        violaciones.push(`${nombre}: contiene clase con paleta fija de Tailwind (usa tokens de la plantilla)`);
      }
      const regexImport = /\bfrom\s+['"]([^'"]+)['"]/g;
      let match = regexImport.exec(contenido);
      while (match) {
        const mod = match[1];
        if (mod !== 'react' && !mod.startsWith('.')) {
          violaciones.push(`${nombre}: importa dependencia externa no permitida "${mod}"`);
        }
        match = regexImport.exec(contenido);
      }
    }
    expect(violaciones, violaciones.join('\n')).toEqual([]);
  });

  it('12. contraste WCAG AA (>= 4.5:1): todas las paletas de tokens.css cumplen en modo claro y oscuro', () => {
    const css = readFileSync(rutaTokens, 'utf8');

    const bloqueRaiz = css.match(/:root\s*\{([^}]+)\}/);
    const bloqueClaro = css.match(/\[data-theme="light"\]\s*\{([^}]+)\}/);
    expect(bloqueRaiz).not.toBeNull();
    expect(bloqueClaro).not.toBeNull();

    const baseOscuro = extraerVariablesCss(bloqueRaiz[1]);
    const baseClaro = extraerVariablesCss(bloqueClaro[1]);

    const superficiesClaro = [baseClaro['--color-fondo'], baseClaro['--color-superficie'], baseClaro['--color-superficie-2']];
    const superficiesOscuro = [baseOscuro['--color-fondo'], baseOscuro['--color-superficie'], baseOscuro['--color-superficie-2']];

    const regexClaro = /:root\[data-paleta="([a-z0-9-]+)"\]\[data-theme="light"\]\s*\{([^}]+)\}/g;
    const regexOscuro = /:root\[data-paleta="([a-z0-9-]+)"\]\[data-theme="dark"\]\s*\{([^}]+)\}/g;

    const paletasClaro = {};
    const paletasOscuro = {};

    let m = regexClaro.exec(css);
    while (m) {
      paletasClaro[m[1]] = extraerVariablesCss(m[2]);
      m = regexClaro.exec(css);
    }
    m = regexOscuro.exec(css);
    while (m) {
      paletasOscuro[m[1]] = extraerVariablesCss(m[2]);
      m = regexOscuro.exec(css);
    }

    const nombres = Object.keys(paletasClaro);
    expect(nombres.length).toBeGreaterThanOrEqual(6);
    expect(nombres.length).toBeLessThanOrEqual(8);
    expect(nombres).toContain('violeta');

    const fallas = [];
    for (const nombre of nombres) {
      const claro = paletasClaro[nombre];
      const oscuro = paletasOscuro[nombre];
      if (!oscuro) {
        fallas.push(`${nombre}: falta bloque oscuro en tokens.css`);
        continue;
      }

      for (const [modo, vars, superficies] of [
        ['claro', claro, superficiesClaro],
        ['oscuro', oscuro, superficiesOscuro],
      ]) {
        for (const req of ['--color-acento', '--color-acento-hover', '--color-acento-suave', '--color-acento-texto', '--color-sobre-acento', '--color-secundario', '--color-apoyo']) {
          if (!vars[req]) fallas.push(`${nombre} (${modo}): falta token ${req}`);
        }
        const cSobre = razonContraste(vars['--color-acento'], vars['--color-sobre-acento']);
        if (cSobre < 4.5) {
          fallas.push(`${nombre} (${modo}): --color-sobre-acento (${vars['--color-sobre-acento']}) sobre --color-acento (${vars['--color-acento']}) tiene contraste ${cSobre.toFixed(2)} < 4.5`);
        }
        for (const sup of superficies) {
          const cTexto = razonContraste(vars['--color-acento-texto'], sup);
          if (cTexto < 4.5) {
            fallas.push(`${nombre} (${modo}): --color-acento-texto (${vars['--color-acento-texto']}) sobre superficie (${sup}) tiene contraste ${cTexto.toFixed(2)} < 4.5`);
          }
        }
      }
    }

    expect(fallas, fallas.join('\n')).toEqual([]);
  });

  it('13. la vitrina /patrones/efectos muestra los 10 componentes y cambia data-paleta en vivo', () => {
    render(
      <MemoryRouter initialEntries={['/patrones/efectos']}>
        <PatronEfectos />
      </MemoryRouter>
    );

    expect(screen.getByRole('heading', { level: 1, name: 'Efectos y paletas' })).toBeDefined();
    expect(screen.getByText('Style Pack G24')).toBeDefined();
    expect(screen.getByText('Experiencia visual de primer nivel')).toBeDefined();
    expect(screen.getByText('Centro de operaciones en tiempo real')).toBeDefined();
    expect(screen.getByText('TarjetaFoco activa')).toBeDefined();
    expect(screen.getByText('Lote #408 aprobado en catación')).toBeDefined();
    expect(screen.getByText('San José · Operativo')).toBeDefined();
    expect(screen.getByText('Patrón de puntos')).toBeDefined();

    for (const p of CATALOGO_PALETAS) {
      expect(screen.getByRole('button', { name: new RegExp(p.nombre, 'i') })).toBeDefined();
    }

    const btnPastel = screen.getByRole('button', { name: /pastel menta/i });
    fireEvent.click(btnPastel);
    expect(document.documentElement.getAttribute('data-paleta')).toBe('pastel-menta');
    expect(btnPastel.getAttribute('aria-pressed')).toBe('true');
  });

  it('14. la paleta violeta coincide exactamente con los tokens base de 6d419ca y no modifica los botones primarios', () => {
    const css = readFileSync(rutaTokens, 'utf8');
    const bloqueRaiz = css.match(/:root\s*\{([^}]+)\}/);
    const bloqueClaro = css.match(/\[data-theme="light"\]\s*\{([^}]+)\}/);
    expect(bloqueRaiz).not.toBeNull();
    expect(bloqueClaro).not.toBeNull();

    const baseOscuro = extraerVariablesCss(bloqueRaiz[1]);
    const baseClaro = extraerVariablesCss(bloqueClaro[1]);

    const mClaro = css.match(/:root\[data-paleta="violeta"\]\[data-theme="light"\]\s*\{([^}]+)\}/);
    const mOscuro = css.match(/:root\[data-paleta="violeta"\]\[data-theme="dark"\]\s*\{([^}]+)\}/);
    expect(mClaro).not.toBeNull();
    expect(mOscuro).not.toBeNull();

    const violetaClaro = extraerVariablesCss(mClaro[1]);
    const violetaOscuro = extraerVariablesCss(mOscuro[1]);

    const tokensAComparar = [
      '--color-acento',
      '--color-acento-hover',
      '--color-acento-suave',
      '--color-acento-texto',
      '--color-sobre-acento',
      '--color-secundario',
      '--color-apoyo',
    ];

    for (const token of tokensAComparar) {
      expect(violetaClaro[token], `violeta claro ${token}`).toBe(baseClaro[token]);
      expect(violetaOscuro[token], `violeta oscuro ${token}`).toBe(baseOscuro[token]);
    }

    // Ninguna paleta en tokens.css debe sobreescribir los botones primarios
    const regexBloquePaleta = /:root\[data-paleta="[a-z0-9-]+"[^\{]*\{([^}]+)\}/g;
    let matchBloque = regexBloquePaleta.exec(css);
    while (matchBloque) {
      const vars = extraerVariablesCss(matchBloque[1]);
      expect(vars['--color-btn-primario-bg'], 'no debe alterar --color-btn-primario-bg').toBeUndefined();
      expect(vars['--color-btn-primario-texto'], 'no debe alterar --color-btn-primario-texto').toBeUndefined();
      expect(vars['--color-btn-primario-hover'], 'no debe alterar --color-btn-primario-hover').toBeUndefined();
      matchBloque = regexBloquePaleta.exec(css);
    }
  });

  it('15. useContador limita t a [0, 1] y nunca produce valores negativos si ahora < inicio en el primer cuadro', () => {
    const originalRaf = window.requestAnimationFrame;
    const originalPerf = window.performance.now;
    const originalMatchMedia = window.matchMedia;

    try {
      window.matchMedia = () => ({ matches: false, addEventListener: () => {}, removeEventListener: () => {} });
      let callbackRaf = null;
      window.requestAnimationFrame = (cb) => {
        callbackRaf = cb;
        return 1;
      };
      const tiempoInicio = 1000;
      window.performance.now = () => tiempoInicio;

      function TestHarness() {
        const val = useContador(100, 900);
        return <span data-testid="val">{val}</span>;
      }

      render(<TestHarness />);
      // Simulamos que el primer cuadro de requestAnimationFrame se ejecuta con timestamp anterior a inicio
      expect(callbackRaf).toBeTypeOf('function');
      act(() => {
        callbackRaf(tiempoInicio - 50);
      });
      const valor = Number(screen.getByTestId('val').textContent);
      expect(valor).toBeGreaterThanOrEqual(0);
      expect(valor).toBe(0);
    } finally {
      window.requestAnimationFrame = originalRaf;
      window.performance.now = originalPerf;
      window.matchMedia = originalMatchMedia;
    }
  });

  it('16. la vitrina PatronEfectos restaura APP.paleta en document.documentElement al desmontarse', () => {
    document.documentElement.setAttribute('data-paleta', APP.paleta || 'violeta');

    const { unmount } = render(
      <MemoryRouter initialEntries={['/patrones/efectos']}>
        <PatronEfectos />
      </MemoryRouter>
    );

    const btnCoral = screen.getByRole('button', { name: /coral/i });
    fireEvent.click(btnCoral);
    expect(document.documentElement.getAttribute('data-paleta')).toBe('coral');

    unmount();
    expect(document.documentElement.getAttribute('data-paleta')).toBe(APP.paleta || 'violeta');
  });
});

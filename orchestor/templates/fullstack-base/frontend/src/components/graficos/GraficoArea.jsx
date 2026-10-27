import React, { useId, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { maximoLimpio, marcas, trazoSuave } from './escalas.js';

const ANCHO = 720;
const ALTO = 240;
const MARGEN = { arriba: 12, derecha: 12, abajo: 28, izquierda: 52 };

// Gráfico de área con línea suave, cuadrícula, eje Y con marcas y detalle al pasar el cursor.
// datos: [{ etiqueta: '1 oct', valor: 1200 }]. formato: (n) => texto (por ejemplo formatearMoneda).
// La descripción accesible (`titulo` y `resumen`) es obligatoria: el SVG es una imagen para lectores de pantalla.
// formatoDetalle formatea el valor exacto del punto bajo el cursor (por defecto, el mismo `formato` del eje).
export function GraficoArea({ datos = [], titulo, resumen, formato = (n) => String(n), formatoDetalle, alto = ALTO, cadaEtiqueta }) {
  const detalle = formatoDetalle || formato;
  const idBase = useId().replace(/[^a-zA-Z0-9_-]/g, '');
  const [activo, setActivo] = useState(null);

  const geo = useMemo(() => {
    const anchoUtil = ANCHO - MARGEN.izquierda - MARGEN.derecha;
    const altoUtil = alto - MARGEN.arriba - MARGEN.abajo;
    const max = maximoLimpio(Math.max(0, ...datos.map((d) => d.valor)));
    const x = (i) => MARGEN.izquierda + (datos.length <= 1 ? anchoUtil / 2 : (anchoUtil * i) / (datos.length - 1));
    const y = (v) => MARGEN.arriba + altoUtil - (v / max) * altoUtil;
    const puntos = datos.map((d, i) => [x(i), y(d.valor)]);
    const linea = trazoSuave(puntos);
    const base = MARGEN.arriba + altoUtil;
    const area = puntos.length
      ? `${linea} L${puntos[puntos.length - 1][0]},${base} L${puntos[0][0]},${base} Z`
      : '';
    return { max, x, y, puntos, linea, area, base, anchoUtil };
  }, [datos, alto]);

  const salto = cadaEtiqueta || Math.max(1, Math.ceil(datos.length / 8));

  function moverCursor(evento) {
    const caja = evento.currentTarget.getBoundingClientRect();
    if (!caja.width || datos.length === 0) return;
    const xSvg = ((evento.clientX - caja.left) / caja.width) * ANCHO;
    let cercano = 0;
    geo.puntos.forEach(([px], i) => {
      if (Math.abs(px - xSvg) < Math.abs(geo.puntos[cercano][0] - xSvg)) cercano = i;
    });
    setActivo(cercano);
  }

  const punto = activo !== null ? geo.puntos[activo] : null;

  // Último punto visitado: al salir del gráfico el detalle se desvanece en su lugar, sin saltar.
  const cursorRef = useRef(null);
  const [ultimo, setUltimo] = useState(null);
  useLayoutEffect(() => {
    if (activo === null || !geo.puntos[activo]) return;
    const [x, y] = geo.puntos[activo];
    setUltimo({ indice: activo });
    const el = cursorRef.current;
    if (!el) return;
    el.style.setProperty('--cursor-x', `${x}px`);
    el.style.setProperty('--cursor-y', `${y}px`);
    el.style.setProperty('--detalle-x', `${Math.min(Math.max(x - 70, MARGEN.izquierda), ANCHO - MARGEN.derecha - 140)}px`);
    el.style.setProperty('--detalle-y', `${Math.max(y - 64, 0)}px`);
  }, [activo, geo]);

  return (
    <figure className="grafico grafico-area">
      <svg
        viewBox={`0 0 ${ANCHO} ${alto}`}
        role="img"
        aria-labelledby={`${idBase}-titulo ${idBase}-resumen`}
        onMouseMove={moverCursor}
        onMouseLeave={() => setActivo(null)}
      >
        <title id={`${idBase}-titulo`}>{titulo}</title>
        <desc id={`${idBase}-resumen`}>{resumen}</desc>
        <defs>
          <linearGradient id={`${idBase}-relleno`} x1="0" x2="0" y1="0" y2="1">
            <stop offset="0%" className="grafico-relleno-inicio" />
            <stop offset="100%" className="grafico-relleno-fin" />
          </linearGradient>
        </defs>

        {marcas(geo.max).map((m) => (
          <g key={m} className="grafico-cuadricula">
            <line x1={MARGEN.izquierda} x2={ANCHO - MARGEN.derecha} y1={geo.y(m)} y2={geo.y(m)} />
            <text x={MARGEN.izquierda - 8} y={geo.y(m)} textAnchor="end" dominantBaseline="middle">
              {formato(m)}
            </text>
          </g>
        ))}

        {datos.map((d, i) => (i % salto === 0 ? (
          <text key={d.etiqueta} className="grafico-eje-x" x={geo.x(i)} y={alto - 8} textAnchor="middle">
            {d.etiqueta}
          </text>
        ) : null))}

        <path className="grafico-area-relleno" d={geo.area} fill={`url(#${idBase}-relleno)`} />
        <path className="grafico-area-linea" d={geo.linea} pathLength="1" />

        {/* El cursor siempre está montado: se desliza entre puntos con transiciones CSS (ver theme.css). */}
        <g className={`grafico-cursor ${punto ? 'visible' : ''}`.trim()} aria-hidden="true" ref={cursorRef}>
          <line className="grafico-cursor-linea" x1="0" x2="0" y1={MARGEN.arriba} y2={geo.base} />
          <circle className="grafico-cursor-punto" cx="0" cy="0" r="5" />
          <g className="grafico-detalle">
            <rect width="140" height="48" rx="8" />
            <text x="12" y="21" className="grafico-detalle-valor">{ultimo ? detalle(datos[ultimo.indice]?.valor ?? 0) : ''}</text>
            <text x="12" y="38" className="grafico-detalle-etiqueta">{ultimo ? datos[ultimo.indice]?.etiqueta : ''}</text>
          </g>
        </g>
      </svg>
    </figure>
  );
}

export default GraficoArea;

import React, { useId, useMemo } from 'react';
import { maximoLimpio, marcas } from './escalas.js';

const ANCHO = 1080;
const MARGEN = { arriba: 28, derecha: 12, abajo: 28, izquierda: 44 };

// Gráfico de barras verticales con animación de crecimiento.
// datos: [{ etiqueta, valor, tono?: 'acento'|'exito'|'aviso'|'error'|'neutro' }].
// umbrales opcionales: [{ indice, etiqueta, tono }] dibuja una línea vertical marcada antes de esa barra.
export function GraficoBarras({ datos = [], titulo, resumen, formato = (n) => String(n), alto = 240, umbrales = [], cadaEtiqueta }) {
  const idBase = useId().replace(/[^a-zA-Z0-9_-]/g, '');

  const geo = useMemo(() => {
    const anchoUtil = ANCHO - MARGEN.izquierda - MARGEN.derecha;
    const altoUtil = alto - MARGEN.arriba - MARGEN.abajo;
    const max = maximoLimpio(Math.max(0, ...datos.map((d) => d.valor)));
    const paso = datos.length ? anchoUtil / datos.length : anchoUtil;
    const ancho = Math.max(2, paso * 0.72);
    const y = (v) => MARGEN.arriba + altoUtil - (v / max) * altoUtil;
    return { max, paso, ancho, y, base: MARGEN.arriba + altoUtil };
  }, [datos, alto]);

  const salto = cadaEtiqueta || Math.max(1, Math.ceil(datos.length / 10));

  return (
    <figure className="grafico grafico-barras">
      <svg viewBox={`0 0 ${ANCHO} ${alto}`} role="img" aria-labelledby={`${idBase}-titulo ${idBase}-resumen`}>
        <title id={`${idBase}-titulo`}>{titulo}</title>
        <desc id={`${idBase}-resumen`}>{resumen}</desc>

        {marcas(geo.max).map((m) => (
          <g key={m} className="grafico-cuadricula">
            <line x1={MARGEN.izquierda} x2={ANCHO - MARGEN.derecha} y1={geo.y(m)} y2={geo.y(m)} />
            <text x={MARGEN.izquierda - 8} y={geo.y(m)} textAnchor="end" dominantBaseline="middle">
              {formato(m)}
            </text>
          </g>
        ))}

        <g className="grafico-barras-grupo">
          {datos.map((d, i) => {
            const x = MARGEN.izquierda + geo.paso * i + (geo.paso - geo.ancho) / 2;
            const yTope = geo.y(d.valor);
            return (
              <rect
                key={`${d.etiqueta}-${i}`}
                className={`grafico-barra grafico-tono-${d.tono || 'acento'}`}
                x={x}
                y={yTope}
                width={geo.ancho}
                height={Math.max(0, geo.base - yTope)}
                rx={Math.min(4, geo.ancho / 3)}
              >
                <title>{`${d.etiqueta}: ${formato(d.valor)}`}</title>
              </rect>
            );
          })}
        </g>

        {datos.map((d, i) => (i % salto === 0 ? (
          <text key={`eje-${d.etiqueta}-${i}`} className="grafico-eje-x" x={MARGEN.izquierda + geo.paso * (i + 0.5)} y={alto - 8} textAnchor="middle">
            {d.etiqueta}
          </text>
        ) : null))}

        {umbrales.map((u) => {
          const x = MARGEN.izquierda + geo.paso * u.indice;
          return (
            <g key={`${u.etiqueta}-${u.indice}`} className={`grafico-umbral grafico-tono-${u.tono || 'aviso'}`}>
              <line x1={x} x2={x} y1={MARGEN.arriba - 6} y2={geo.base} />
              <rect x={x - 18} y={2} width="36" height="20" rx="10" />
              <text x={x} y={16} textAnchor="middle">{u.etiqueta}</text>
            </g>
          );
        })}
      </svg>
    </figure>
  );
}

export default GraficoBarras;

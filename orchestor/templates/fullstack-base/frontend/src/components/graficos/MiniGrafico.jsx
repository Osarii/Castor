import React, { useMemo } from 'react';
import { trazoSuave } from './escalas.js';

// Línea pequeña de tendencia para tarjetas de métricas. Decorativa: el valor se da en texto al lado.
export function MiniGrafico({ valores = [], ancho = 96, alto = 32, className = '' }) {
  const d = useMemo(() => {
    if (valores.length < 2) return '';
    const min = Math.min(...valores);
    const max = Math.max(...valores);
    const rango = max - min || 1;
    const puntos = valores.map((v, i) => [
      (i / (valores.length - 1)) * (ancho - 4) + 2,
      alto - 3 - ((v - min) / rango) * (alto - 6),
    ]);
    return trazoSuave(puntos);
  }, [valores, ancho, alto]);

  return (
    <svg className={`mini-grafico ${className}`.trim()} width={ancho} height={alto} viewBox={`0 0 ${ancho} ${alto}`} aria-hidden="true" focusable="false">
      <path d={d} pathLength="1" />
    </svg>
  );
}

export default MiniGrafico;

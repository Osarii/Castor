// Inspirado en Magic UI (Number Ticker), MIT, https://magicui.design/docs/components/number-ticker
import React from 'react';
import { useContador } from '../graficos/useContador.js';

export function Contador({
  valor = 0,
  duracion = 900,
  decimales = 0,
  prefijo = '',
  sufijo = '',
  formato,
  tono = 'neutro',
  className = '',
  ...resto
}) {
  const objetivo = Number(valor) || 0;
  const actual = useContador(objetivo, duracion);
  const redondeado = decimales > 0 ? Number(actual.toFixed(decimales)) : Math.round(actual);
  const texto = typeof formato === 'function'
    ? formato(redondeado)
    : new Intl.NumberFormat('es-CR', {
      minimumFractionDigits: decimales,
      maximumFractionDigits: decimales,
    }).format(redondeado);

  return (
    <span
      className={`efecto-contador relative inline-flex items-center gap-2 tabular-nums font-semibold text-texto data-[tono=acento]:text-acento-texto data-[tono=exito]:text-exito data-[tono=aviso]:text-aviso data-[tono=apoyo]:text-apoyo ${className}`.trim()}
      data-tono={tono}
      {...resto}
    >
      <span
        className="efecto-contador-pulso w-1.5 h-1.5 rounded-full bg-current opacity-75 animate-efecto-pulso motion-reduce:animate-none"
        aria-hidden="true"
      />
      <span className="efecto-contador-valor">{prefijo}{texto}{sufijo}</span>
    </span>
  );
}

export default Contador;

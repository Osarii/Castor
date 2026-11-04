// Inspirado en Magic UI (Dot Pattern / Grid Pattern), MIT, https://magicui.design/docs/components/dot-pattern
import React, { useId } from 'react';

export function FondoPatron({
  children,
  variante = 'puntos',
  mascara = 'radial',
  tono = 'acento',
  densidad = 'media',
  className = '',
  ...resto
}) {
  const rawId = useId();
  const patronId = `patron-${rawId.replace(/[^a-zA-Z0-9_-]/g, '')}`;
  const paso = densidad === 'alta' ? 16 : densidad === 'baja' ? 32 : 24;

  return (
    <div
      className={`efecto-fondo-patron relative overflow-hidden rounded-lg border border-borde bg-superficie p-6 ${className}`.trim()}
      data-variante={variante}
      data-mascara={mascara}
      data-tono={tono}
      data-densidad={densidad}
      {...resto}
    >
      <svg
        className="efecto-fondo-patron-svg absolute inset-0 w-full h-full pointer-events-none text-acento opacity-25 data-[tono=neutro]:text-texto-atenuado data-[tono=neutro]:opacity-20 data-[tono=secundario]:text-secundario data-[tono=secundario]:opacity-25 data-[mascara=radial]:[mask-image:radial-gradient(ellipse_at_center,black_35%,transparent_80%)] data-[mascara=radial]:[-webkit-mask-image:radial-gradient(ellipse_at_center,black_35%,transparent_80%)] data-[mascara=arriba]:[mask-image:linear-gradient(to_bottom,black_20%,transparent_90%)] data-[mascara=arriba]:[-webkit-mask-image:linear-gradient(to_bottom,black_20%,transparent_90%)]"
        data-tono={tono}
        data-mascara={mascara}
        aria-hidden="true"
        focusable="false"
      >
        <defs>
          {variante === 'cuadricula' && (
            <pattern id={patronId} width={paso} height={paso} patternUnits="userSpaceOnUse">
              <path d={`M ${paso} 0 L 0 0 0 ${paso}`} fill="none" stroke="currentColor" strokeWidth="1" />
            </pattern>
          )}
          {variante === 'hexagonos' && (
            <pattern id={patronId} width="28" height="24" patternUnits="userSpaceOnUse">
              <path
                d="M14 0 L28 8 L28 16 L14 24 L0 16 L0 8 Z"
                fill="none"
                stroke="currentColor"
                strokeWidth="1"
              />
            </pattern>
          )}
          {variante !== 'cuadricula' && variante !== 'hexagonos' && (
            <pattern id={patronId} width={paso} height={paso} patternUnits="userSpaceOnUse">
              <circle cx={paso / 2} cy={paso / 2} r="1.5" fill="currentColor" />
            </pattern>
          )}
        </defs>
        <rect width="100%" height="100%" fill={`url(#${patronId})`} />
      </svg>
      {children && <div className="efecto-fondo-patron-contenido relative z-10">{children}</div>}
    </div>
  );
}

export default FondoPatron;

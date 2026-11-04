// Inspirado en Magic UI (Animated Shiny Text), MIT, https://magicui.design/docs/components/animated-shiny-text
import React from 'react';

export function TextoBrillo({
  children,
  velocidad = 'media',
  tono = 'acento',
  como: Etiqueta = 'span',
  className = '',
  ...resto
}) {
  return (
    <Etiqueta
      className={`efecto-texto-brillo relative inline-flex items-center overflow-hidden py-0.5 px-2.5 rounded-full bg-acento-suave text-acento-texto font-semibold data-[tono=neutro]:bg-superficie-2 data-[tono=neutro]:text-texto ${className}`.trim()}
      data-velocidad={velocidad}
      data-tono={tono}
      {...resto}
    >
      <span
        className="efecto-texto-brillo-destello absolute inset-0 pointer-events-none bg-[linear-gradient(110deg,transparent_25%,var(--color-superficie)_50%,transparent_75%)] opacity-60 -translate-x-[120%] animate-efecto-destello data-[velocidad=lenta]:animate-efecto-destello-lento data-[velocidad=rapida]:animate-efecto-destello-rapido motion-reduce:animate-none"
        data-velocidad={velocidad}
        aria-hidden="true"
      />
      <span className="efecto-texto-brillo-contenido relative z-10">{children}</span>
    </Etiqueta>
  );
}

export default TextoBrillo;

// Inspirado en Magic UI (Animated Gradient Text), MIT, https://magicui.design/docs/components/animated-gradient-text
import React from 'react';

export function TextoDegradado({
  children,
  velocidad = 'media',
  variante = 'acento',
  como: Etiqueta = 'span',
  className = '',
  ...resto
}) {
  return (
    <Etiqueta
      className={`efecto-texto-degradado relative inline-flex items-center font-semibold ${className}`.trim()}
      data-velocidad={velocidad}
      data-variante={variante}
      {...resto}
    >
      <span
        className="efecto-texto-degradado-halo absolute -inset-y-0.5 -inset-x-1.5 rounded-sm bg-[radial-gradient(circle,var(--color-acento-suave)_0%,transparent_75%)] pointer-events-none opacity-55 animate-efecto-halo data-[velocidad=lenta]:animate-efecto-halo-lento data-[velocidad=rapida]:animate-efecto-halo-rapido motion-reduce:animate-none"
        data-velocidad={velocidad}
        aria-hidden="true"
      />
      <span
        className="efecto-texto-degradado-contenido relative z-10 bg-clip-text text-transparent bg-linear-to-r from-acento-texto via-acento to-apoyo data-[variante=aurora]:from-acento data-[variante=aurora]:via-exito data-[variante=aurora]:to-apoyo data-[variante=amanecer]:from-acento data-[variante=amanecer]:via-aviso data-[variante=amanecer]:to-error motion-reduce:bg-none motion-reduce:text-acento-texto"
        data-variante={variante}
      >
        {children}
      </span>
    </Etiqueta>
  );
}

export default TextoDegradado;

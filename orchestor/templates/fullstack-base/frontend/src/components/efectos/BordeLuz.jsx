// Inspirado en Magic UI (Border Beam), MIT, https://magicui.design/docs/components/border-beam
import React from 'react';

const CLASES_HAZ_BASE = 'efecto-borde-luz-haz absolute top-0 left-0 w-24 h-1 rounded-full bg-linear-to-r from-transparent via-acento to-apoyo data-[tono=exito]:via-exito data-[tono=exito]:to-acento data-[tono=apoyo]:via-apoyo data-[tono=apoyo]:to-acento data-[tamano=sm]:w-16 data-[tamano=sm]:h-0.5 data-[tamano=lg]:w-36 data-[tamano=lg]:h-1 [offset-path:rect(0_100%_100%_0_round_16px)] animate-efecto-borde data-[velocidad=lenta]:animate-efecto-borde-lento data-[velocidad=rapida]:animate-efecto-borde-rapido motion-reduce:animate-none';

export function BordeLuz({
  children,
  velocidad = 'media',
  tono = 'acento',
  tamano = 'md',
  className = '',
  ...resto
}) {
  if (children !== undefined && children !== null) {
    return (
      <div
        className={`efecto-borde-luz-contenedor relative rounded-lg bg-superficie border border-borde p-6 overflow-hidden shadow-sm ${className}`.trim()}
        data-velocidad={velocidad}
        data-tono={tono}
        data-tamano={tamano}
        {...resto}
      >
        <span
          className="efecto-borde-luz absolute inset-0 rounded-[inherit] pointer-events-none overflow-hidden"
          aria-hidden="true"
        >
          <span
            className={CLASES_HAZ_BASE}
            data-velocidad={velocidad}
            data-tono={tono}
            data-tamano={tamano}
          />
        </span>
        <div className="efecto-borde-luz-contenido relative z-10">{children}</div>
      </div>
    );
  }

  return (
    <span
      className={`efecto-borde-luz absolute inset-0 rounded-[inherit] pointer-events-none overflow-hidden ${className}`.trim()}
      data-velocidad={velocidad}
      data-tono={tono}
      data-tamano={tamano}
      aria-hidden="true"
      {...resto}
    >
      <span
        className={CLASES_HAZ_BASE}
        data-velocidad={velocidad}
        data-tono={tono}
        data-tamano={tamano}
      />
    </span>
  );
}

export default BordeLuz;

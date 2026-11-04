// Inspirado en Magic UI (Marquee), MIT, https://magicui.design/docs/components/marquee
import React from 'react';

function permiteCopiaAnimada() {
  return typeof window !== 'undefined'
    && typeof window.matchMedia === 'function'
    && !window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

const CLASES_ITEM = 'efecto-marquesina-item inline-flex items-center gap-2 py-1.5 px-3 rounded-full bg-superficie border border-borde text-sm font-medium text-texto whitespace-nowrap';

export function Marquesina({
  items,
  children,
  velocidad = 'media',
  direccion = 'izquierda',
  pausarAlPasar = true,
  className = '',
  ...resto
}) {
  const elementos = Array.isArray(items)
    ? items.map((item, i) => (
      <span key={typeof item === 'object' && item !== null ? (item.id ?? i) : i} className={CLASES_ITEM}>
        {typeof item === 'object' && item !== null && !React.isValidElement(item)
          ? (item.etiqueta || item.titulo || String(item))
          : item}
      </span>
    ))
    : React.Children.map(children, (hijo, i) => (
      <span key={i} className={CLASES_ITEM}>{hijo}</span>
    ));

  const duplicar = permiteCopiaAnimada();

  return (
    <div
      className={`efecto-marquesina group relative overflow-hidden rounded-md border border-borde-suave bg-superficie-2 py-3 px-0 ${className}`.trim()}
      data-velocidad={velocidad}
      data-direccion={direccion}
      data-pausa={pausarAlPasar ? 'true' : 'false'}
      {...resto}
    >
      <span
        className="efecto-marquesina-esfume absolute inset-0 pointer-events-none z-10 bg-[linear-gradient(90deg,var(--color-superficie-2)_0%,transparent_10%,transparent_90%,var(--color-superficie-2)_100%)]"
        aria-hidden="true"
      />
      <div
        className="efecto-marquesina-carril flex w-max gap-4 animate-efecto-marquesina data-[velocidad=lenta]:animate-efecto-marquesina-lenta data-[velocidad=rapida]:animate-efecto-marquesina-rapida data-[direccion=derecha]:[animation-direction:reverse] data-[pausa=true]:group-hover:[animation-play-state:paused] motion-reduce:animate-none"
        data-velocidad={velocidad}
        data-direccion={direccion}
        data-pausa={pausarAlPasar ? 'true' : 'false'}
      >
        <div className="efecto-marquesina-pista flex items-center gap-4 px-2">{elementos}</div>
        {duplicar && (
          <div className="efecto-marquesina-pista efecto-marquesina-copia flex items-center gap-4 px-2" aria-hidden="true">
            {elementos}
          </div>
        )}
      </div>
    </div>
  );
}

export default Marquesina;

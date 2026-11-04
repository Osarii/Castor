// Inspirado en Magic UI (Bento Grid), MIT, https://magicui.design/docs/components/bento-grid
import React from 'react';

export function TarjetaBento({
  titulo,
  descripcion,
  insignia,
  span = '1',
  fila = '1',
  tono = 'neutro',
  adorno,
  acciones,
  children,
  className = '',
  ...resto
}) {
  return (
    <article
      className={`tarjeta efecto-bento-tarjeta group relative flex flex-col justify-between gap-4 overflow-hidden animate-none transition-[transform,opacity] duration-200 hover:-translate-y-0.5 motion-reduce:transition-none motion-reduce:hover:translate-y-0 data-[span=2]:md:col-span-2 data-[span=3]:md:col-span-3 data-[fila=2]:md:row-span-2 data-[tono=acento]:bg-[linear-gradient(160deg,var(--color-superficie)_55%,var(--color-acento-suave)_100%)] ${className}`.trim()}
      data-span={String(span)}
      data-fila={String(fila)}
      data-tono={tono}
      {...resto}
    >
      <span
        className="efecto-bento-resplandor absolute -top-10 -right-10 w-40 h-40 rounded-full pointer-events-none opacity-70 transition-[transform,opacity] duration-200 group-hover:scale-115 group-hover:opacity-100 motion-reduce:transition-none bg-[radial-gradient(circle,var(--color-acento-suave)_0%,transparent_70%)] data-[tono=apoyo]:bg-[radial-gradient(circle,var(--color-info-bg)_0%,transparent_70%)]"
        data-tono={tono}
        aria-hidden="true"
      />
      {adorno && (
        <div className="efecto-bento-adorno relative z-10" aria-hidden="true">
          {adorno}
        </div>
      )}
      <div className="efecto-bento-contenido relative z-10 flex flex-col gap-2">
        {insignia && <span className="insignia insignia-info efecto-bento-insignia self-start">{insignia}</span>}
        {titulo && <h3 className="tarjeta-titulo efecto-bento-titulo">{titulo}</h3>}
        {descripcion && <p className="tarjeta-subtitulo efecto-bento-descripcion">{descripcion}</p>}
        {children && <div className="efecto-bento-cuerpo">{children}</div>}
        {acciones && <div className="efecto-bento-acciones mt-2 flex items-center gap-2">{acciones}</div>}
      </div>
    </article>
  );
}

export function RejillaBento({
  items,
  children,
  columnas = '3',
  className = '',
  ...resto
}) {
  return (
    <div
      className={`efecto-rejilla-bento grid grid-cols-1 md:grid-cols-3 data-[columnas=2]:md:grid-cols-2 data-[columnas=4]:md:grid-cols-4 gap-4 ${className}`.trim()}
      data-columnas={String(columnas)}
      {...resto}
    >
      {Array.isArray(items) && items.map((item, indice) => (
        <TarjetaBento key={item.id || indice} {...item} />
      ))}
      {children}
    </div>
  );
}

export default RejillaBento;

// Inspirado en Magic UI (Animated List), MIT, https://magicui.design/docs/components/animated-list
import React from 'react';

export function ListaAnimada({
  items,
  children,
  velocidad = 'media',
  direccion = 'arriba',
  vacio = 'Sin elementos para mostrar.',
  className = '',
  ...resto
}) {
  const hijos = React.Children.toArray(children);
  const lista = Array.isArray(items) ? items : hijos;

  if (lista.length === 0) {
    return (
      <div
        className={`efecto-lista-animada-vacia flex items-center gap-3 p-4 rounded-md border border-dashed border-borde text-texto-atenuado text-sm ${className}`.trim()}
        data-velocidad={velocidad}
        data-direccion={direccion}
        {...resto}
      >
        <span className="efecto-lista-animada-punto w-2 h-2 shrink-0 rounded-full bg-acento" aria-hidden="true" />
        <span>{vacio}</span>
      </div>
    );
  }

  return (
    <ul
      className={`efecto-lista-animada list-none m-0 p-0 flex flex-col gap-3 ${className}`.trim()}
      data-velocidad={velocidad}
      data-direccion={direccion}
      {...resto}
    >
      {lista.map((item, indice) => {
        const esObjeto = item && typeof item === 'object' && !React.isValidElement(item);
        const clave = esObjeto ? (item.id ?? indice) : indice;
        const tono = esObjeto ? (item.tono || 'acento') : 'acento';
        const orden = String(Math.min(indice, 9));

        return (
          <li
            key={clave}
            className="efecto-lista-animada-item flex items-start gap-3 py-3 px-4 rounded-md bg-superficie-2 border border-borde-suave animate-efecto-entrada data-[velocidad=rapida]:animate-efecto-entrada-rapida data-[velocidad=lenta]:animate-efecto-entrada-lenta data-[orden=1]:[animation-delay:70ms] data-[orden=2]:[animation-delay:140ms] data-[orden=3]:[animation-delay:210ms] data-[orden=4]:[animation-delay:280ms] data-[orden=5]:[animation-delay:350ms] data-[orden=6]:[animation-delay:420ms] data-[orden=7]:[animation-delay:490ms] data-[orden=8]:[animation-delay:560ms] data-[orden=9]:[animation-delay:630ms] motion-reduce:animate-none"
            data-orden={orden}
            data-tono={tono}
            data-velocidad={velocidad}
          >
            <span
              className="efecto-lista-animada-punto w-2 h-2 mt-1.5 shrink-0 rounded-full bg-acento data-[tono=exito]:bg-exito data-[tono=aviso]:bg-aviso data-[tono=error]:bg-error"
              data-tono={tono}
              aria-hidden="true"
            />
            {esObjeto ? (
              <div className="efecto-lista-animada-cuerpo flex-1 min-w-0">
                <div className="efecto-lista-animada-fila flex items-baseline justify-between gap-2">
                  <strong className="efecto-lista-animada-titulo text-sm font-semibold text-texto">{item.titulo}</strong>
                  {item.meta && <span className="efecto-lista-animada-meta text-xs text-texto-atenuado">{item.meta}</span>}
                </div>
                {item.descripcion && (
                  <p className="efecto-lista-animada-descripcion mt-0.5 mb-0 text-sm text-texto-secundario">{item.descripcion}</p>
                )}
              </div>
            ) : (
              <div className="efecto-lista-animada-cuerpo flex-1 min-w-0">{item}</div>
            )}
          </li>
        );
      })}
    </ul>
  );
}

export default ListaAnimada;

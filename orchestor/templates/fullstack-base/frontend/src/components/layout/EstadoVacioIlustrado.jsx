import React from 'react';

export function EstadoVacioIlustrado({
  titulo = 'No hay resultados que coincidan',
  descripcion = 'Prueba ajustando los filtros de búsqueda o restablece los criterios seleccionados.',
  accion = null,
  className = '',
}) {
  return (
    <div className={`estado-vacio-ilustrado ${className}`.trim()}>
      <div className="ilustracion-css" aria-hidden="true">
        <div className="ilustracion-circulo">
          <div className="ilustracion-rectangulo" />
        </div>
      </div>
      <h3 className="estado-vacio-titulo">{titulo}</h3>
      <p className="estado-vacio-desc">{descripcion}</p>
      {accion && <div className="estado-vacio-accion">{accion}</div>}
    </div>
  );
}

export default EstadoVacioIlustrado;

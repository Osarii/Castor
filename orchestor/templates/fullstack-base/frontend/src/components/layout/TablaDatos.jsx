import React from 'react';
import EstadoVacioIlustrado from './EstadoVacioIlustrado.jsx';

export function TablaDatos({
  columnas = [],
  datos = [],
  filtroBusqueda = '',
  onBusqueda = null,
  placeholderBusqueda = 'Buscar registros…',
  filtroSelector = null,
  paginaActual = 1,
  totalPaginas = 1,
  onPaginaAnterior = null,
  onPaginaSiguiente = null,
  totalRegistros = 0,
  ariaLabel = 'Tabla de datos',
  className = '',
}) {
  const hayBarraSuperior = Boolean(onBusqueda || filtroSelector);

  return (
    <div className={`tabla-datos-contenedor ${className}`.trim()}>
      {hayBarraSuperior && (
        <div className="tabla-datos-barra">
          {onBusqueda && (
            <input
              type="search"
              className="input tabla-datos-busqueda"
              placeholder={placeholderBusqueda}
              value={filtroBusqueda}
              onChange={(e) => onBusqueda(e.target.value)}
              aria-label={placeholderBusqueda}
            />
          )}
          {filtroSelector && (
            <div className="tabla-datos-filtros">
              {filtroSelector}
            </div>
          )}
        </div>
      )}

      {datos.length === 0 ? (
        <EstadoVacioIlustrado
          titulo="No se encontraron registros"
          descripcion="Prueba modificando los términos de búsqueda o limpiando los filtros."
        />
      ) : (
        <div className="tabla-contenedor">
          <table className="tabla" aria-label={ariaLabel}>
            <thead>
              <tr>
                {columnas.map((col) => {
                  const claseAlineacion = col.alineacion === 'num' ? 'num' : col.alineacion === 'derecha' ? 'texto-derecha' : '';
                  return (
                    <th key={col.clave} className={claseAlineacion}>
                      {col.titulo}
                    </th>
                  );
                })}
              </tr>
            </thead>
            <tbody>
              {datos.map((fila, filaIdx) => (
                <tr key={fila.id || filaIdx}>
                  {columnas.map((col) => {
                    const claseAlineacion = col.alineacion === 'num' ? 'num' : col.alineacion === 'derecha' ? 'texto-derecha' : '';
                    const contenido = col.render ? col.render(fila) : fila[col.clave];

                    return (
                      <td key={col.clave} className={claseAlineacion}>
                        {contenido}
                      </td>
                    );
                  })}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {totalPaginas > 1 && (
        <div className="tabla-datos-paginacion">
          <span>
            Página <strong>{paginaActual}</strong> de <strong>{totalPaginas}</strong> ({totalRegistros} registros)
          </span>
          <div className="grupo-botones">
            <button
              type="button"
              className="btn btn-sm btn-secundario"
              onClick={onPaginaAnterior}
              disabled={paginaActual <= 1}
            >
              Anterior
            </button>
            <button
              type="button"
              className="btn btn-sm btn-secundario"
              onClick={onPaginaSiguiente}
              disabled={paginaActual >= totalPaginas}
            >
              Siguiente
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

export default TablaDatos;

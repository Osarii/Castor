import React from 'react';
import { Icono } from '../icons/Icono.jsx';
import { EstadoDatos } from './EstadoDatos.jsx';

// Tabla conectada a useRecurso: búsqueda, filtros, orden por columna, paginación, exportar a CSV
// y acciones por fila (editar y eliminar). Toda la lógica vive en el hook; aquí solo se dibuja.
//   columnas: [{ clave, titulo, ordenable?, alineacion?: 'num', render?(fila) }]
//   acciones: (fila) => <botones/>  (por ejemplo Editar y Eliminar)
//   filtrosExtra: controles adicionales para la barra (por ejemplo un CampoSelect de categoría)
export function TablaRecurso({ recurso, columnas, acciones, filtrosExtra, etiqueta, placeholderBusqueda = 'Buscar…', textoVacio, accionVacio }) {
  const { datos, total, pagina, paginas, cargando, error, busqueda, setBusqueda, orden, ordenarPor, setPagina, recargar, urlCsv } = recurso;
  const hayBusqueda = Boolean(busqueda) || Object.values(recurso.filtros || {}).some(Boolean);

  return (
    <div className="tabla-recurso">
      <div className="tabla-recurso-barra">
        <label className="tabla-recurso-busqueda">
          <Icono nombre="buscar" tamano={16} />
          <span className="sr-only">{placeholderBusqueda}</span>
          <input
            type="search"
            className="input"
            placeholder={placeholderBusqueda}
            value={busqueda}
            onChange={(e) => setBusqueda(e.target.value)}
          />
        </label>
        {filtrosExtra}
        <span className="tabla-recurso-total" aria-live="polite">
          {cargando ? 'Cargando…' : `${total} ${total === 1 ? 'registro' : 'registros'}`}
        </span>
        {urlCsv && (
          <a className="btn btn-secundario btn-sm" href={urlCsv} download>
            <Icono nombre="documento" tamano={14} />
            Exportar CSV
          </a>
        )}
      </div>

      <EstadoDatos
        loading={cargando && datos.length === 0}
        error={error}
        onReintentar={recargar}
        vacio={!cargando && !error && datos.length === 0}
        tituloVacio={hayBusqueda ? 'Sin resultados' : 'Todavía no hay registros'}
        mensajeVacio={hayBusqueda ? 'Prueba con otra búsqueda o quita los filtros.' : textoVacio}
        accionVacio={hayBusqueda ? null : accionVacio}
      >
        <div className={`tabla-contenedor ${cargando ? 'actualizando' : ''}`.trim()}>
          <table className="tabla" aria-label={etiqueta} aria-busy={cargando}>
            <thead>
              <tr>
                {columnas.map((col) => {
                  const activa = orden.campo === col.clave;
                  const clase = col.alineacion === 'num' ? 'num' : '';
                  return (
                    <th
                      key={col.clave}
                      className={clase}
                      aria-sort={activa ? (orden.dir === 'asc' ? 'ascending' : 'descending') : undefined}
                    >
                      {col.ordenable ? (
                        <button type="button" className={`tabla-orden ${activa ? 'activa' : ''}`.trim()} onClick={() => ordenarPor(col.clave)}>
                          {col.titulo}
                          <span className={`tabla-orden-flecha ${activa && orden.dir === 'desc' ? 'desc' : ''}`.trim()} aria-hidden="true" />
                        </button>
                      ) : col.titulo}
                    </th>
                  );
                })}
                {acciones && <th className="texto-derecha"><span className="sr-only">Acciones</span></th>}
              </tr>
            </thead>
            <tbody>
              {datos.map((fila) => (
                <tr key={fila.id}>
                  {columnas.map((col) => (
                    <td key={col.clave} className={col.alineacion === 'num' ? 'num' : ''}>
                      {col.render ? col.render(fila) : fila[col.clave]}
                    </td>
                  ))}
                  {acciones && <td className="tabla-acciones">{acciones(fila)}</td>}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </EstadoDatos>

      {paginas > 1 && (
        <nav className="tabla-recurso-paginacion" aria-label="Paginación">
          <span>Página {pagina} de {paginas}</span>
          <div className="grupo-botones">
            <button type="button" className="btn btn-sm btn-secundario" onClick={() => setPagina(pagina - 1)} disabled={pagina <= 1}>
              Anterior
            </button>
            <button type="button" className="btn btn-sm btn-secundario" onClick={() => setPagina(pagina + 1)} disabled={pagina >= paginas}>
              Siguiente
            </button>
          </div>
        </nav>
      )}
    </div>
  );
}

export default TablaRecurso;

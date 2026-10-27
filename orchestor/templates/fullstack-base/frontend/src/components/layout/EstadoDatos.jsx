import React from 'react';

export function EstadoDatos({
  loading = false,
  error = null,
  vacio = false,
  textoCargando = 'Cargando datos…',
  tituloVacio = 'No hay datos para mostrar',
  mensajeVacio = 'Aún no se han registrado elementos.',
  accionVacio = null,
  onReintentar = null,
  children = null,
  className = '',
}) {
  if (loading) {
    return (
      <div className={`estado-datos-cargando cargando ${className}`.trim()} aria-live="polite">
        <span className="spinner" aria-hidden="true" />
        <span>{textoCargando}</span>
      </div>
    );
  }

  if (error) {
    const mensaje = typeof error === 'string'
      ? error
      : (error && error.message) || 'Ocurrió un error inesperado al cargar los datos.';

    return (
      <div className={`aviso aviso-error ${className}`.trim()} role="alert">
        <span className="aviso-icono-error" aria-hidden="true">!</span>
        <div className="aviso-cuerpo">
          <strong className="aviso-titulo">Error al procesar la solicitud</strong>
          <span className="aviso-texto">{mensaje}</span>
          {onReintentar && (
            <div className="aviso-acciones">
              <button
                type="button"
                className="btn btn-sm btn-secundario"
                onClick={onReintentar}
              >
                Reintentar
              </button>
            </div>
          )}
        </div>
      </div>
    );
  }

  if (vacio) {
    return (
      <div className={`estado-vacio ${className}`.trim()}>
        <div className="estado-vacio-icono" aria-hidden="true">
          <span className="estado-vacio-simbolo" />
        </div>
        <h3 className="estado-vacio-titulo">{tituloVacio}</h3>
        <p className="estado-vacio-desc">{mensajeVacio}</p>
        {accionVacio && <div className="estado-vacio-accion">{accionVacio}</div>}
      </div>
    );
  }

  return children;
}

export default EstadoDatos;

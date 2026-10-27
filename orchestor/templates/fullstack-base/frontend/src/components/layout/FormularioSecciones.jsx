import React from 'react';

export function FormularioSeccion({
  id,
  titulo,
  descripcion,
  children,
  className = '',
}) {
  return (
    <div className={`formulario-seccion-fila ${className}`.trim()} id={id}>
      <div className="formulario-seccion-info">
        <h3 className="formulario-seccion-titulo">{titulo}</h3>
        {descripcion && <p className="formulario-seccion-desc">{descripcion}</p>}
      </div>
      <div className="formulario-seccion-campos">
        {children}
      </div>
    </div>
  );
}

export function FormularioSecciones({ children, className = '', onSubmit }) {
  return (
    <form className={`formulario-secciones ${className}`.trim()} onSubmit={onSubmit}>
      {children}
    </form>
  );
}

export default FormularioSecciones;

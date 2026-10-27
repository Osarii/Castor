import React from "react";

export function RejillaListaFormulario({ formulario, listado, children, className = "", ...resto }) {
  if (children) {
    return (
      <div className={`rejilla-lista-formulario ${className}`.trim()} {...resto}>
        {children}
      </div>
    );
  }

  return (
    <div className={`rejilla-lista-formulario ${className}`.trim()} {...resto}>
      <div className="rejilla-col-formulario">{formulario}</div>
      <div className="rejilla-col-listado">{listado}</div>
    </div>
  );
}

export default RejillaListaFormulario;

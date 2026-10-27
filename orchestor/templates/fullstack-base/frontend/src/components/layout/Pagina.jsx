import React from "react";

export function Pagina({ titulo, descripcion, acciones, children, className = "" }) {
  return (
    <div className={`pagina ${className}`.trim()}>
      <header className="pagina-cabecera">
        <div>
          <h1 className="pagina-titulo">{titulo}</h1>
          {descripcion && <p className="pagina-descripcion">{descripcion}</p>}
        </div>
        {acciones && <div className="pagina-acciones">{acciones}</div>}
      </header>
      <div className="pagina-contenido">
        {children}
      </div>
    </div>
  );
}

export default Pagina;

import React, { useId } from "react";

export function Seccion({ titulo, subtitulo, acciones, children, id, className = "", ...resto }) {
  const autoId = useId();
  const tituloId = `titulo-${id || autoId.replace(/[^a-zA-Z0-9_-]/g, "")}`;

  return (
    <section
      className={`tarjeta seccion ${className}`.trim()}
      id={id}
      aria-labelledby={tituloId}
      {...resto}
    >
      <div className="tarjeta-cabecera seccion-cabecera">
        <div>
          <h2 id={tituloId} className="tarjeta-titulo">{titulo}</h2>
          {subtitulo && <p className="tarjeta-subtitulo">{subtitulo}</p>}
        </div>
        {acciones && <div className="seccion-acciones">{acciones}</div>}
      </div>
      <div className="tarjeta-cuerpo">
        {children}
      </div>
    </section>
  );
}

export default Seccion;

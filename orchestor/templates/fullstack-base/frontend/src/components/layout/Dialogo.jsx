import React, { useEffect, useId, useRef } from 'react';
import { Icono } from '../icons/Icono.jsx';

// Ventana modal accesible (elemento <dialog> nativo: atrapa el foco y se cierra con Escape).
// Úsala para editar un registro sin salir del listado:
//   <Dialogo abierto={editando !== null} titulo="Editar producto" onCerrar={() => setEditando(null)}>
//     <form>…</form>
//   </Dialogo>
export function Dialogo({ abierto, titulo, descripcion, onCerrar, children, ancho = 'normal' }) {
  const ref = useRef(null);
  const tituloId = useId();

  useEffect(() => {
    const dialogo = ref.current;
    if (!dialogo || typeof dialogo.showModal !== 'function') return;
    if (abierto && !dialogo.open) dialogo.showModal();
    if (!abierto && dialogo.open) dialogo.close();
  }, [abierto]);

  if (!abierto) return null;

  return (
    <dialog
      ref={ref}
      className={`dialogo dialogo-${ancho}`}
      aria-labelledby={tituloId}
      onCancel={(e) => { e.preventDefault(); onCerrar(); }}
    >
      <div className="dialogo-cabecera">
        <div>
          <h2 id={tituloId} className="dialogo-titulo">{titulo}</h2>
          {descripcion && <p className="dialogo-mensaje">{descripcion}</p>}
        </div>
        <button type="button" className="btn btn-fantasma btn-icono" onClick={onCerrar}>
          <Icono nombre="cerrar" />
          <span className="sr-only">Cerrar</span>
        </button>
      </div>
      {children}
    </dialog>
  );
}

export default Dialogo;

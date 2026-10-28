import React, { useRef } from 'react';
import { useIndicador } from '../app/useIndicador.js';

// Control segmentado para cambiar la vista de un gráfico o tabla (por ejemplo 7 días / 30 días).
// opciones: [{ valor, etiqueta }]. Cada opción es un botón con aria-pressed; una pastilla se desliza a la activa.
export function Segmentado({ opciones = [], valor, onCambio, etiqueta }) {
  const grupoRef = useRef(null);
  useIndicador(grupoRef, '.segmentado-opcion.activo', valor);

  return (
    <div className="segmentado con-indicador" role="group" aria-label={etiqueta} ref={grupoRef}>
      <span className="indicador-deslizante" aria-hidden="true" />
      {opciones.map((opcion) => (
        <button
          key={opcion.valor}
          type="button"
          className={`segmentado-opcion ${opcion.valor === valor ? 'activo' : ''}`.trim()}
          aria-pressed={opcion.valor === valor}
          onClick={() => onCambio(opcion.valor)}
        >
          {opcion.etiqueta}
        </button>
      ))}
    </div>
  );
}

export default Segmentado;

import React, { useState, useRef, useEffect, useId } from 'react';

export function MenuAcciones({
  label = 'Acciones',
  acciones = [],
  className = '',
  botonTexto = '⋯',
}) {
  const [abierto, setAbierto] = useState(false);
  const contenedorRef = useRef(null);
  const menuId = useId();

  useEffect(() => {
    function handleClickFuera(evento) {
      if (contenedorRef.current && !contenedorRef.current.contains(evento.target)) {
        setAbierto(false);
      }
    }

    function handleKeyDown(evento) {
      if (evento.key === 'Escape') {
        setAbierto(false);
      }
    }

    if (abierto) {
      document.addEventListener('mousedown', handleClickFuera);
      document.addEventListener('keydown', handleKeyDown);
    }

    return () => {
      document.removeEventListener('mousedown', handleClickFuera);
      document.removeEventListener('keydown', handleKeyDown);
    };
  }, [abierto]);

  return (
    <div ref={contenedorRef} className={`menu-acciones-contenedor ${className}`.trim()}>
      <button
        type="button"
        className="btn btn-sm btn-secundario"
        aria-label={label}
        aria-haspopup="menu"
        aria-expanded={abierto}
        aria-controls={menuId}
        onClick={() => setAbierto(!abierto)}
      >
        {botonTexto}
      </button>

      {abierto && (
        <div
          id={menuId}
          className="menu-acciones-desplegable"
          role="menu"
          aria-label={label}
        >
          {acciones.map((acc, idx) => (
            <button
              key={idx}
              type="button"
              role="menuitem"
              className={`menu-acciones-item ${acc.peligro ? 'menu-acciones-item-peligro' : ''}`.trim()}
              onClick={() => {
                setAbierto(false);
                if (acc.onClick) acc.onClick();
              }}
              disabled={acc.disabled}
            >
              {acc.etiqueta}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export default MenuAcciones;

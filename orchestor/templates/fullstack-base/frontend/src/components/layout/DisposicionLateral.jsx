import React, { useState } from 'react';

export function DisposicionLateral({
  barraLateral,
  children,
  className = '',
}) {
  const [colapsadaMovil, setColapsadaMovil] = useState(true);

  return (
    <div className={`layout-lateral ${className}`.trim()}>
      <div className="layout-lateral-toggle-movil">
        <button
          type="button"
          className="btn btn-sm btn-secundario"
          aria-expanded={!colapsadaMovil}
          aria-label="Alternar menú lateral"
          onClick={() => setColapsadaMovil(!colapsadaMovil)}
        >
          {colapsadaMovil ? 'Mostrar menú lateral' : 'Ocultar menú lateral'}
        </button>
      </div>

      <aside className={`layout-lateral-aside ${colapsadaMovil ? 'colapsada' : ''}`.trim()} aria-label="Navegación lateral">
        {barraLateral}
      </aside>

      <div className="layout-lateral-principal">
        {children}
      </div>
    </div>
  );
}

export default DisposicionLateral;

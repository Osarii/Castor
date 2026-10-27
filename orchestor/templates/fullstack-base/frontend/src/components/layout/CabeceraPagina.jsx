import React from 'react';
import { Link } from 'react-router-dom';

export function CabeceraPagina({
  migas = [],
  titulo,
  descripcion,
  acciones,
  className = '',
}) {
  return (
    <header className={`pagina-cabecera ${className}`.trim()}>
      <div>
        {migas.length > 0 && (
          <nav className="migas-pan" aria-label="Migas de pan">
            {migas.map((miga, idx) => {
              const esUltima = idx === migas.length - 1;
              return (
                <React.Fragment key={idx}>
                  {idx > 0 && <span className="miga-separador" aria-hidden="true">/</span>}
                  {esUltima || !miga.to ? (
                    <span className="miga-actual" aria-current={esUltima ? 'page' : undefined}>
                      {miga.texto}
                    </span>
                  ) : (
                    <Link to={miga.to} className="miga-item">
                      {miga.texto}
                    </Link>
                  )}
                </React.Fragment>
              );
            })}
          </nav>
        )}
        <h1 className="pagina-titulo">{titulo}</h1>
        {descripcion && <p className="pagina-descripcion">{descripcion}</p>}
      </div>
      {acciones && <div className="pagina-acciones">{acciones}</div>}
    </header>
  );
}

export default CabeceraPagina;

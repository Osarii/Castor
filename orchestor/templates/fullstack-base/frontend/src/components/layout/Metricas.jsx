import React from 'react';

export function Metricas({ items = [], metricas, children, className = '' }) {
  const lista = metricas || items;

  if (children) {
    return (
      <div className={`metricas-grid ${className}`.trim()}>
        {children}
      </div>
    );
  }

  return (
    <div className={`metricas-grid ${className}`.trim()}>
      {lista.map((m, idx) => {
        const tieneTendencia = Boolean(m.tendencia && typeof m.tendencia === 'object');
        const tipoTendencia = tieneTendencia ? m.tendencia.tipo || 'exito' : '';
        const claseTendencia = `metrica-tendencia metrica-tendencia-${tipoTendencia}`;

        return (
          <div key={m.id || m.etiqueta || idx} className="tarjeta metrica-tarjeta">
            <span className="metrica-etiqueta">{m.etiqueta}</span>
            <span className="metrica-valor">{m.valor}</span>
            {tieneTendencia && (
              <span className={claseTendencia}>
                <strong>{m.tendencia.valor}</strong>
                {m.tendencia.etiqueta && <span>{m.tendencia.etiqueta}</span>}
              </span>
            )}
            {!tieneTendencia && (m.detalle || m.descripcion) && (
              <span className="metrica-detalle">{m.detalle || m.descripcion}</span>
            )}
          </div>
        );
      })}
    </div>
  );
}

export default Metricas;

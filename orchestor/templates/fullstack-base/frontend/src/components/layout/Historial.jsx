import React from 'react';

// Línea de tiempo de cambios (respuesta de GET /:id/historial en lib/estados.js o leerHistorial).
//   items: [{ id, accion, detalle, usuario, fecha }]   (más reciente primero)
const formato = new Intl.DateTimeFormat('es-CR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });

export function Historial({ items = [], vacio = 'Todavía no hay cambios registrados.' }) {
  if (items.length === 0) return <p className="historial-vacio">{vacio}</p>;
  return (
    <ol className="historial">
      {items.map((h) => (
        <li key={h.id} className="historial-item">
          <span className="historial-punto" aria-hidden="true" />
          <div className="historial-texto">
            <span className="historial-detalle">{h.detalle || h.accion}</span>
            <span className="historial-meta">
              {h.usuario ? `${h.usuario} · ` : ''}
              <time dateTime={h.fecha}>{formato.format(new Date(h.fecha))}</time>
            </span>
          </div>
        </li>
      ))}
    </ol>
  );
}

export default Historial;

import React from 'react';
import { Link } from 'react-router-dom';
import { Icono } from '../icons/Icono.jsx';

// Lista de tareas que requieren atención (panel lateral de un tablero).
// items: [{ id, icono, titulo, descripcion, tono?: 'acento'|'exito'|'aviso'|'error', to? }]
export function ListaPendientes({ items = [], vacio = 'No hay pendientes por ahora.' }) {
  if (items.length === 0) {
    return <p className="pendientes-vacio">{vacio}</p>;
  }

  return (
    <ul className="pendientes escalonado">
      {items.map((item) => {
        const contenido = (
          <>
            <span className={`pendiente-icono tono-${item.tono || 'acento'}`}>
              <Icono nombre={item.icono || 'info'} />
            </span>
            <span className="pendiente-texto">
              <span className="pendiente-titulo">{item.titulo}</span>
              {item.descripcion && <span className="pendiente-descripcion">{item.descripcion}</span>}
            </span>
            {item.to && <Icono nombre="flecha" tamano={16} className="pendiente-flecha" />}
          </>
        );
        return (
          <li key={item.id || item.titulo}>
            {item.to ? (
              <Link to={item.to} className="pendiente pendiente-enlace">{contenido}</Link>
            ) : (
              <div className="pendiente">{contenido}</div>
            )}
          </li>
        );
      })}
    </ul>
  );
}

export default ListaPendientes;

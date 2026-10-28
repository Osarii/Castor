import React, { useState } from 'react';
import { Icono } from '../icons/Icono.jsx';

// Tablero por etapas. Cada tarjeta se mueve solo a los estados permitidos:
// arrastrando entre columnas o con el botón «Mover» (accesible por teclado).
//   columnas: [{ estado: 'abierto', titulo: 'Abiertos', tono: 'info' }]
//   items: registros con `id` y `estado`
//   siguientes(item) → ['en_proceso', …]   (lo que permite el flujo del backend)
//   onMover(item, nuevoEstado)              (normalmente flujoApi(...).cambiarEstado y recargar)
//   renderTarjeta(item) → contenido de la tarjeta
export function Kanban({ columnas, items, siguientes, onMover, renderTarjeta, etiqueta = 'Tablero' }) {
  const [arrastrado, setArrastrado] = useState(null);
  const [menuAbierto, setMenuAbierto] = useState(null);
  const permitidos = arrastrado ? siguientes(arrastrado) : [];

  function soltar(evento, estado) {
    evento.preventDefault();
    if (arrastrado && permitidos.includes(estado)) onMover(arrastrado, estado);
    setArrastrado(null);
  }

  return (
    <div className="kanban" role="region" aria-label={etiqueta}>
      {columnas.map((col) => {
        const propios = items.filter((i) => i.estado === col.estado);
        const valida = arrastrado && permitidos.includes(col.estado);
        return (
          <section
            key={col.estado}
            className={`kanban-columna ${valida ? 'destino-valido' : ''} ${arrastrado && !valida && arrastrado.estado !== col.estado ? 'destino-invalido' : ''}`.trim()}
            aria-labelledby={`kanban-${col.estado}`}
            onDragOver={(e) => { if (valida) e.preventDefault(); }}
            onDrop={(e) => soltar(e, col.estado)}
          >
            <header className="kanban-columna-cabecera">
              <span className={`kanban-punto tono-${col.tono || 'acento'}`} aria-hidden="true" />
              <h3 id={`kanban-${col.estado}`} className="kanban-columna-titulo">{col.titulo}</h3>
              <span className="kanban-contador" aria-label={`${propios.length} elementos`}>{propios.length}</span>
            </header>
            <ul className="kanban-lista">
              {propios.map((item) => {
                const opciones = siguientes(item);
                return (
                  <li
                    key={item.id}
                    className={`kanban-tarjeta ${arrastrado?.id === item.id ? 'arrastrando' : ''}`.trim()}
                    draggable={opciones.length > 0}
                    onDragStart={(e) => { e.dataTransfer.effectAllowed = 'move'; setArrastrado(item); }}
                    onDragEnd={() => setArrastrado(null)}
                  >
                    {renderTarjeta(item)}
                    {opciones.length > 0 && (
                      <div className="kanban-mover">
                        <button
                          type="button"
                          className="btn btn-sm btn-fantasma"
                          aria-expanded={menuAbierto === item.id}
                          aria-label={`Mover ${String(item.titulo || item.nombre || item.id)}`}
                          onClick={() => setMenuAbierto(menuAbierto === item.id ? null : item.id)}
                        >
                          Mover
                          <Icono nombre="flecha" tamano={14} />
                        </button>
                        {menuAbierto === item.id && (
                          <div className="kanban-opciones" role="group" aria-label="Mover a">
                            {opciones.map((estado) => (
                              <button
                                key={estado}
                                type="button"
                                className="btn btn-sm btn-secundario"
                                onClick={() => { setMenuAbierto(null); onMover(item, estado); }}
                              >
                                {columnas.find((c) => c.estado === estado)?.titulo || estado}
                              </button>
                            ))}
                          </div>
                        )}
                      </div>
                    )}
                  </li>
                );
              })}
              {propios.length === 0 && <li className="kanban-vacio">Sin elementos</li>}
            </ul>
          </section>
        );
      })}
    </div>
  );
}

export default Kanban;

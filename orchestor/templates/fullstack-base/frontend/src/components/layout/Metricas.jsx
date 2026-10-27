import React from 'react';
import { Icono } from '../icons/Icono.jsx';
import { MiniGrafico } from '../graficos/MiniGrafico.jsx';
import { useContador } from '../graficos/useContador.js';

function ValorAnimado({ numero, formato }) {
  const actual = useContador(numero);
  return formato(actual);
}

// Cada métrica: { etiqueta, valor, icono?, detalle?, tono?, serie?, numero?, formato?,
//   tendencia?: { valor, etiqueta?, tipo: 'exito'|'error'|'neutro' } }
// - tono: 'exito' | 'aviso' | 'error' | 'info' | 'acento' tiñe la tarjeta.
// - serie: arreglo de números para el minigráfico de tendencia.
// - numero + formato: el valor sube animado desde 0 (formato recibe el número y devuelve texto).
export function Metricas({ items = [], metricas, children, className = '' }) {
  const lista = metricas || items;

  if (children) {
    return (
      <div className={`metricas-grid escalonado ${className}`.trim()}>
        {children}
      </div>
    );
  }

  return (
    <div className={`metricas-grid escalonado ${className}`.trim()}>
      {lista.map((m, idx) => {
        const tieneTendencia = Boolean(m.tendencia && typeof m.tendencia === 'object');
        const tipoTendencia = tieneTendencia ? m.tendencia.tipo || 'exito' : '';
        const claseTendencia = `metrica-tendencia metrica-tendencia-${tipoTendencia}`;
        const animado = Number.isFinite(m.numero) && typeof m.formato === 'function';

        return (
          <div key={m.id || m.etiqueta || idx} className={`tarjeta metrica-tarjeta ${m.tono ? `metrica-tono-${m.tono}` : ''}`.trim()}>
            <div className="metrica-cabecera">
              <span className="metrica-etiqueta">{m.etiqueta}</span>
              {m.icono && (
                <span className="metrica-icono">
                  <Icono nombre={m.icono} />
                </span>
              )}
            </div>
            <span className="metrica-valor">
              {animado ? <ValorAnimado numero={m.numero} formato={m.formato} /> : m.valor}
            </span>
            <div className="metrica-pie">
              {tieneTendencia && (
                <span className={claseTendencia}>
                  <strong>{m.tendencia.valor}</strong>
                  {m.tendencia.etiqueta && <span>{m.tendencia.etiqueta}</span>}
                </span>
              )}
              {!tieneTendencia && (m.detalle || m.descripcion) && (
                <span className="metrica-detalle">{m.detalle || m.descripcion}</span>
              )}
              {Array.isArray(m.serie) && m.serie.length > 1 && <MiniGrafico valores={m.serie} />}
            </div>
          </div>
        );
      })}
    </div>
  );
}

export default Metricas;

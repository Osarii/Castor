// Inspirado en Magic UI (Magic Card), MIT, https://magicui.design/docs/components/magic-card
import React, { useState } from 'react';

function calcularZona(evento, elemento) {
  if (!elemento || typeof elemento.getBoundingClientRect !== 'function') return 'centro';
  const rect = elemento.getBoundingClientRect();
  if (!rect.width || !rect.height) return 'centro';
  const rx = (evento.clientX - rect.left) / rect.width;
  const ry = (evento.clientY - rect.top) / rect.height;
  const col = rx < 0.34 ? 'oeste' : rx > 0.66 ? 'este' : 'centro';
  const fila = ry < 0.34 ? 'norte' : ry > 0.66 ? 'sur' : 'centro';
  if (fila === 'centro' && col === 'centro') return 'centro';
  if (fila === 'centro') return col;
  if (col === 'centro') return fila;
  return fila === 'norte' ? `nor${col}` : `sur${col}`;
}

export function TarjetaFoco({
  children,
  titulo,
  subtitulo,
  tono = 'acento',
  intensidad = 'media',
  className = '',
  onMouseMove,
  onMouseEnter,
  onMouseLeave,
  ...resto
}) {
  const [zona, setZona] = useState('centro');
  const [activo, setActivo] = useState(false);

  const manejarMovimiento = (e) => {
    setZona(calcularZona(e, e.currentTarget));
    setActivo(true);
    if (typeof onMouseMove === 'function') onMouseMove(e);
  };

  const manejarEntrada = (e) => {
    setActivo(true);
    if (typeof onMouseEnter === 'function') onMouseEnter(e);
  };

  const manejarSalida = (e) => {
    setActivo(false);
    setZona('centro');
    if (typeof onMouseLeave === 'function') onMouseLeave(e);
  };

  return (
    <div
      className={`tarjeta efecto-tarjeta-foco relative overflow-hidden animate-none transition-[transform,opacity] duration-200 motion-reduce:transition-none ${className}`.trim()}
      data-tono={tono}
      data-intensidad={intensidad}
      data-zona={zona}
      data-activo={activo ? 'true' : 'false'}
      onMouseMove={manejarMovimiento}
      onMouseEnter={manejarEntrada}
      onMouseLeave={manejarSalida}
      {...resto}
    >
      <span
        className="efecto-tarjeta-foco-luz absolute top-1/2 left-1/2 w-[260px] h-[260px] -mt-[130px] -ml-[130px] rounded-full pointer-events-none opacity-35 scale-95 transition-[transform,opacity] duration-200 ease-out motion-reduce:transition-none bg-[radial-gradient(circle,var(--color-acento-suave)_0%,transparent_70%)] data-[tono=apoyo]:bg-[radial-gradient(circle,var(--color-info-bg)_0%,transparent_70%)] data-[tono=exito]:bg-[radial-gradient(circle,var(--color-exito-bg)_0%,transparent_70%)] data-[intensidad=alta]:opacity-55 data-[activo=true]:opacity-95 data-[activo=true]:scale-110 data-[zona=noroeste]:-translate-x-[42%] data-[zona=noroeste]:-translate-y-[42%] data-[zona=norte]:-translate-y-[42%] data-[zona=noreste]:translate-x-[42%] data-[zona=noreste]:-translate-y-[42%] data-[zona=oeste]:-translate-x-[42%] data-[zona=este]:translate-x-[42%] data-[zona=suroeste]:-translate-x-[42%] data-[zona=suroeste]:translate-y-[42%] data-[zona=sur]:translate-y-[42%] data-[zona=sureste]:translate-x-[42%] data-[zona=sureste]:translate-y-[42%]"
        data-tono={tono}
        data-intensidad={intensidad}
        data-zona={zona}
        data-activo={activo ? 'true' : 'false'}
        aria-hidden="true"
      />
      {(titulo || subtitulo) && (
        <div className="tarjeta-cabecera efecto-tarjeta-foco-cabecera relative z-10">
          <div>
            {titulo && <h3 className="tarjeta-titulo">{titulo}</h3>}
            {subtitulo && <p className="tarjeta-subtitulo">{subtitulo}</p>}
          </div>
        </div>
      )}
      <div className="efecto-tarjeta-foco-cuerpo relative z-10">{children}</div>
    </div>
  );
}

export default TarjetaFoco;

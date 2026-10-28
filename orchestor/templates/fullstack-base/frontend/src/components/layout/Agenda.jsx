import React, { useMemo } from 'react';
import { Icono } from '../icons/Icono.jsx';
import { Segmentado } from './Segmentado.jsx';

// Agenda por día y por semana con huecos libres visibles.
//   eventos: [{ id, inicio: 'AAAA-MM-DDTHH:MM', fin, titulo, detalle?, tono? }]
//   fecha: 'AAAA-MM-DD' del día mostrado; vista: 'dia' | 'semana'
//   onCambiarFecha(fecha), onCambiarVista(vista), onElegirHueco(inicio, fin)  (abre el formulario de reserva)
//   horaInicio / horaFin / minutosPorHueco definen la jornada (por defecto 8:00–18:00 cada 30 min)
const DIAS = ['lun', 'mar', 'mié', 'jue', 'vie', 'sáb', 'dom'];
const pad = (n) => String(n).padStart(2, '0');
const aTexto = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const deTexto = (t) => { const [a, m, d] = t.split('-').map(Number); return new Date(a, m - 1, d); };
const sumarDias = (t, n) => { const d = deTexto(t); d.setDate(d.getDate() + n); return aTexto(d); };
const lunesDe = (t) => { const d = deTexto(t); const dia = (d.getDay() + 6) % 7; return sumarDias(t, -dia); };
const tituloDia = (t) => new Intl.DateTimeFormat('es-CR', { weekday: 'long', day: 'numeric', month: 'long' }).format(deTexto(t));

export function huecosDelDia(fecha, eventos, { horaInicio = 8, horaFin = 18, minutosPorHueco = 30 } = {}) {
  const huecos = [];
  for (let m = horaInicio * 60; m < horaFin * 60; m += minutosPorHueco) {
    const inicio = `${fecha}T${pad(Math.floor(m / 60))}:${pad(m % 60)}`;
    const finM = m + minutosPorHueco;
    const fin = `${fecha}T${pad(Math.floor(finM / 60))}:${pad(finM % 60)}`;
    const evento = eventos.find((e) => e.inicio < fin && e.fin > inicio);
    huecos.push({ inicio, fin, evento, empieza: evento && evento.inicio >= inicio && evento.inicio < fin });
  }
  return huecos;
}

export function Agenda({ eventos = [], fecha, vista = 'dia', onCambiarFecha, onCambiarVista, onElegirHueco, horaInicio = 8, horaFin = 18, minutosPorHueco = 30 }) {
  const opciones = { horaInicio, horaFin, minutosPorHueco };
  const dias = useMemo(() => (vista === 'semana' ? Array.from({ length: 7 }, (_, i) => sumarDias(lunesDe(fecha), i)) : [fecha]), [vista, fecha]);
  const delDia = (d) => eventos.filter((e) => e.inicio.slice(0, 10) === d).sort((a, b) => a.inicio.localeCompare(b.inicio));
  const paso = vista === 'semana' ? 7 : 1;

  return (
    <div className="agenda">
      <div className="agenda-barra">
        <div className="grupo-botones">
          <button type="button" className="btn btn-sm btn-secundario btn-icono" onClick={() => onCambiarFecha(sumarDias(fecha, -paso))}>
            <Icono nombre="flecha" tamano={14} className="icono-invertido" /><span className="sr-only">Anterior</span>
          </button>
          <button type="button" className="btn btn-sm btn-secundario" onClick={() => onCambiarFecha(aTexto(new Date()))}>Hoy</button>
          <button type="button" className="btn btn-sm btn-secundario btn-icono" onClick={() => onCambiarFecha(sumarDias(fecha, paso))}>
            <Icono nombre="flecha" tamano={14} /><span className="sr-only">Siguiente</span>
          </button>
        </div>
        <h3 className="agenda-titulo" aria-live="polite">
          {vista === 'semana' ? `Semana del ${tituloDia(dias[0])}` : tituloDia(fecha)}
        </h3>
        <Segmentado etiqueta="Vista de la agenda" valor={vista} onCambio={onCambiarVista} opciones={[{ valor: 'dia', etiqueta: 'Día' }, { valor: 'semana', etiqueta: 'Semana' }]} />
      </div>

      {vista === 'dia' ? (
        <ol className="agenda-dia" aria-label={`Horario del ${tituloDia(fecha)}`}>
          {huecosDelDia(fecha, delDia(fecha), opciones).map((h) => (
            <li key={h.inicio} className={`agenda-hueco ${h.evento ? 'ocupado' : 'libre'}`}>
              <span className="agenda-hora">{h.inicio.slice(11)}</span>
              {h.evento ? (
                h.empieza ? (
                  <div className={`agenda-evento tono-${h.evento.tono || 'acento'}`}>
                    <strong>{h.evento.titulo}</strong>
                    <span>{h.evento.inicio.slice(11)}–{h.evento.fin.slice(11)}{h.evento.detalle ? ` · ${h.evento.detalle}` : ''}</span>
                  </div>
                ) : <span className="agenda-continua" aria-label={`Ocupado por ${h.evento.titulo}`} />
              ) : (
                <button type="button" className="agenda-libre" aria-label={`Libre de ${h.inicio.slice(11)} a ${h.fin.slice(11)}${onElegirHueco ? ', reservar' : ''}`} onClick={() => onElegirHueco?.(h.inicio, h.fin)}>
                  Libre
                  {onElegirHueco && <span className="agenda-libre-accion"><Icono nombre="mas" tamano={14} />Reservar</span>}
                </button>
              )}
            </li>
          ))}
        </ol>
      ) : (
        <div className="agenda-semana">
          {dias.map((d, i) => {
            const propios = delDia(d);
            const libres = huecosDelDia(d, propios, opciones).filter((h) => !h.evento).length;
            const esHoy = d === aTexto(new Date());
            return (
              <section key={d} className={`agenda-columna ${esHoy ? 'hoy' : ''}`.trim()} aria-label={tituloDia(d)}>
                <button type="button" className="agenda-columna-cabecera" onClick={() => { onCambiarFecha(d); onCambiarVista('dia'); }}>
                  <span className="agenda-dia-nombre">{DIAS[i]}</span>
                  <span className="agenda-dia-numero">{Number(d.slice(8))}</span>
                </button>
                <ul className="agenda-columna-lista">
                  {propios.map((e) => (
                    <li key={e.id} className={`agenda-evento compacto tono-${e.tono || 'acento'}`}>
                      <span>{e.inicio.slice(11)}</span>
                      <strong>{e.titulo}</strong>
                    </li>
                  ))}
                </ul>
                <span className="agenda-libres">{libres} {libres === 1 ? 'hueco libre' : 'huecos libres'}</span>
              </section>
            );
          })}
        </div>
      )}
    </div>
  );
}

export default Agenda;

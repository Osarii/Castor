import React, { useMemo, useState } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { NavPatrones } from '../../components/layout/NavPatrones.jsx';
import { ListaPendientes } from '../../components/layout/ListaPendientes.jsx';
import { Kanban } from '../../components/layout/Kanban.jsx';
import { Historial } from '../../components/layout/Historial.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { useAvisos } from '../../components/app/Interaccion.jsx';

// Patrón de proceso por etapas (mesa de ayuda): métricas, alertas calculadas, tablero kanban que solo
// permite transiciones válidas, y detalle con historial. En una app real:
//   backend: crearFlujo + rutasFlujo (lib/estados.js), crearAlertas (lib/alertas.js)
//   frontend: flujoApi('/api/tickets').cambiarEstado(id, estado) y .historial(id)
// Aquí el flujo vive en memoria para que el patrón funcione sin backend.

const TRANSICIONES = {
  abierto: ['en_proceso'],
  en_proceso: ['resuelto', 'abierto'],
  resuelto: ['cerrado', 'en_proceso'],
  cerrado: [],
};
const COLUMNAS = [
  { estado: 'abierto', titulo: 'Abiertos', tono: 'info' },
  { estado: 'en_proceso', titulo: 'En proceso', tono: 'aviso' },
  { estado: 'resuelto', titulo: 'Resueltos', tono: 'exito' },
  { estado: 'cerrado', titulo: 'Cerrados', tono: 'acento' },
];
const PRIORIDAD = { alta: 'insignia-error', media: 'insignia-aviso', baja: 'insignia-neutra' };
const HACE = (horas) => new Date(Date.now() - horas * 3600000).toISOString();

const INICIALES = [
  { id: 1, titulo: 'No imprime la impresora de recepción', solicitante: 'Hotel Arenal', prioridad: 'alta', estado: 'abierto', abierto: HACE(30) },
  { id: 2, titulo: 'Correo rebotado en ventas', solicitante: 'Ferretería El Roble', prioridad: 'media', estado: 'abierto', abierto: HACE(3) },
  { id: 3, titulo: 'Licencia de antivirus vencida', solicitante: 'Clínica Santa Ana', prioridad: 'alta', estado: 'en_proceso', abierto: HACE(52) },
  { id: 4, titulo: 'Usuario nuevo para contabilidad', solicitante: 'Soda La Esquina', prioridad: 'baja', estado: 'en_proceso', abierto: HACE(8) },
  { id: 5, titulo: 'Wifi lento en la sala de juntas', solicitante: 'Coopetarrazú', prioridad: 'media', estado: 'resuelto', abierto: HACE(70) },
  { id: 6, titulo: 'Respaldo semanal fallido', solicitante: 'Hotel Arenal', prioridad: 'alta', estado: 'cerrado', abierto: HACE(120) },
];
const SLA_HORAS = 24;

export default function PatronFlujo() {
  const avisos = useAvisos();
  const [tickets, setTickets] = useState(INICIALES);
  const [historial, setHistorial] = useState({});
  const [detalle, setDetalle] = useState(null);

  function mover(ticket, estado) {
    if (!TRANSICIONES[ticket.estado].includes(estado)) {
      avisos.error(`No se puede pasar de «${ticket.estado}» a «${estado}»`);
      return;
    }
    setTickets((lista) => lista.map((t) => (t.id === ticket.id ? { ...t, estado } : t)));
    setHistorial((h) => ({
      ...h,
      [ticket.id]: [{ id: Date.now(), accion: 'estado', detalle: `${ticket.estado} → ${estado}`, usuario: 'Daniela Mora', fecha: new Date().toISOString() }, ...(h[ticket.id] || [])],
    }));
    avisos.exito(`Ticket #${ticket.id} movido a ${COLUMNAS.find((c) => c.estado === estado).titulo.toLowerCase()}`);
  }

  // Alertas: tickets abiertos o en proceso que superan el SLA (en la app real las calcula el backend).
  const alertas = useMemo(() => tickets
    .filter((t) => ['abierto', 'en_proceso'].includes(t.estado) && (Date.now() - Date.parse(t.abierto)) / 3600000 > SLA_HORAS)
    .map((t) => ({ id: t.id, icono: 'alerta', tono: t.prioridad === 'alta' ? 'error' : 'aviso', titulo: `#${t.id} fuera de SLA`, descripcion: `${t.titulo} · ${t.solicitante}` })), [tickets]);

  const abiertos = tickets.filter((t) => t.estado !== 'cerrado').length;

  return (
    <Pagina titulo="Mesa de ayuda" descripcion="Patrón de proceso por etapas: tablero con transiciones válidas, alertas de SLA e historial de cada caso.">
      <NavPatrones />

      <Metricas metricas={[
        { etiqueta: 'Tickets activos', valor: String(abiertos), icono: 'bandeja', tono: 'acento' },
        { etiqueta: 'Fuera de SLA', valor: String(alertas.length), icono: 'alerta', tono: 'error' },
        { etiqueta: 'Resueltos', valor: String(tickets.filter((t) => t.estado === 'resuelto').length), icono: 'check', tono: 'exito' },
        { etiqueta: 'Prioridad alta', valor: String(tickets.filter((t) => t.prioridad === 'alta' && t.estado !== 'cerrado').length), icono: 'etiqueta', tono: 'aviso' },
      ]} />

      <Seccion titulo="Requiere atención" subtitulo={`SLA de ${SLA_HORAS} horas`}>
        <ListaPendientes items={alertas} vacio="Todos los tickets están dentro del SLA." />
      </Seccion>

      <Seccion titulo="Tablero de tickets" subtitulo="Arrastra una tarjeta o usa «Mover». Solo se permiten los cambios del flujo.">
        <Kanban
          etiqueta="Tablero de tickets"
          columnas={COLUMNAS}
          items={tickets}
          siguientes={(t) => TRANSICIONES[t.estado]}
          onMover={mover}
          renderTarjeta={(t) => (
            <button type="button" className="kanban-tarjeta-cuerpo" onClick={() => setDetalle(t)}>
              <span className="kanban-tarjeta-id">#{t.id}</span>
              <strong className="kanban-tarjeta-titulo">{t.titulo}</strong>
              <span className="kanban-tarjeta-meta">
                {t.solicitante}
                <span className={`insignia ${PRIORIDAD[t.prioridad]}`}>{t.prioridad}</span>
              </span>
            </button>
          )}
        />
      </Seccion>

      <Dialogo abierto={detalle !== null} titulo={detalle ? `#${detalle.id} · ${detalle.titulo}` : ''} descripcion={detalle?.solicitante} onCerrar={() => setDetalle(null)}>
        {detalle && <Historial items={historial[detalle.id] || []} vacio="Este ticket aún no cambia de estado." />}
      </Dialogo>
    </Pagina>
  );
}

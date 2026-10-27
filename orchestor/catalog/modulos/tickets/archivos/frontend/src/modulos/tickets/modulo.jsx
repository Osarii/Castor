import React, { useCallback, useEffect, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { ListaPendientes } from '../../components/layout/ListaPendientes.jsx';
import { Segmentado } from '../../components/layout/Segmentado.jsx';
import { Kanban } from '../../components/layout/Kanban.jsx';
import { TablaRecurso } from '../../components/layout/TablaRecurso.jsx';
import { Historial } from '../../components/layout/Historial.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { useAvisos } from '../../components/app/Interaccion.jsx';
import { useSesion } from '../../components/app/Sesion.jsx';
import { useRecurso } from '../../hooks/useRecurso.js';
import { useFormulario } from '../../hooks/useFormulario.js';
import { api, recursoApi, flujoApi } from '../../services/api.js';

// Módulo tickets (catálogo de Castor): mesa de ayuda con tablero, lista, detalle, comentarios,
// historial, asignación (admin) y alertas de SLA. Backend: backend/src/modulos/tickets/index.js.
const ticketsApi = recursoApi('/api/tickets');
const flujo = flujoApi('/api/tickets');
export const COLUMNAS = [
  { estado: 'abierto', titulo: 'Abiertos', tono: 'info' },
  { estado: 'en_proceso', titulo: 'En proceso', tono: 'aviso' },
  { estado: 'resuelto', titulo: 'Resueltos', tono: 'exito' },
  { estado: 'cerrado', titulo: 'Cerrados', tono: 'acento' },
];
const TRANSICIONES = { abierto: ['en_proceso'], en_proceso: ['resuelto', 'abierto'], resuelto: ['cerrado', 'en_proceso'], cerrado: [] };
const PRIORIDADES = [{ value: 'baja', label: 'Baja' }, { value: 'media', label: 'Media' }, { value: 'alta', label: 'Alta' }];
const CLASE_PRIORIDAD = { alta: 'insignia-error', media: 'insignia-aviso', baja: 'insignia-neutra' };
const titulo = (estado) => COLUMNAS.find((c) => c.estado === estado)?.titulo || estado;
const fecha = new Intl.DateTimeFormat('es-CR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });

function useDatos(ruta, dependencia) {
  const [datos, setDatos] = useState(null);
  useEffect(() => {
    let vigente = true;
    api.get(ruta).then((d) => { if (vigente) setDatos(d); }).catch(() => { if (vigente) setDatos(null); });
    return () => { vigente = false; };
  }, [ruta, dependencia]);
  return datos;
}

function NuevoTicket({ onGuardar, onCancelar }) {
  const f = useFormulario({
    inicial: { titulo: '', solicitante: '', prioridad: 'media', descripcion: '' },
    validar: (v) => ({ titulo: !v.titulo.trim() ? 'Escribe un título' : null, solicitante: !v.solicitante.trim() ? 'Indica quién lo solicita' : null }),
  });
  const texto = (id, etiqueta, requerido) => (
    <div className="campo">
      <label className="etiqueta" htmlFor={`ticket-${id}`}>{etiqueta}{requerido && <span className="campo-requerido" aria-hidden="true">*</span>}</label>
      <input id={`ticket-${id}`} className="input" value={f.valores[id]} onChange={f.cambiar(id)} aria-invalid={Boolean(f.errores[id])} aria-describedby={f.errores[id] ? `ticket-${id}-error` : undefined} />
      {f.errores[id] && <span id={`ticket-${id}-error`} className="mensaje-error" role="alert">{f.errores[id]}</span>}
    </div>
  );
  return (
    <form className="formulario" noValidate onSubmit={f.enviar(onGuardar)}>
      {texto('titulo', 'Título', true)}
      <div className="rejilla rejilla-2">
        {texto('solicitante', 'Solicitante', true)}
        <CampoSelect label="Prioridad" placeholder={null} opciones={PRIORIDADES} value={f.valores.prioridad} onChange={f.cambiar('prioridad')} />
      </div>
      <div className="campo">
        <label className="etiqueta" htmlFor="ticket-descripcion">Descripción</label>
        <textarea id="ticket-descripcion" className="textarea" rows={3} value={f.valores.descripcion} onChange={f.cambiar('descripcion')} />
      </div>
      <div className="tarjeta-pie">
        <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>
        <button type="submit" className="btn btn-primario" disabled={f.enviando}>Crear ticket</button>
      </div>
    </form>
  );
}

function DetalleTicket({ ticket, onCambio }) {
  const avisos = useAvisos();
  const { usuario, tieneRol } = useSesion();
  const [version, setVersion] = useState(0);
  const comentarios = useDatos(`/api/tickets/${ticket.id}/comentarios`, version) || [];
  const historial = useDatos(`/api/tickets/${ticket.id}/historial`, version) || [];
  const agentes = useDatos('/api/usuarios?todos=1&rol=agente', tieneRol('admin') ? 1 : 0);
  const [texto, setTexto] = useState('');
  const refrescar = () => { setVersion((v) => v + 1); onCambio(); };

  async function accion(promesa, exito) {
    try { await promesa; avisos.exito(exito); refrescar(); } catch (err) { avisos.error(err.message); }
  }

  const siguientes = TRANSICIONES[ticket.estado].filter((e) => e !== 'cerrado' || tieneRol('admin'));
  return (
    <div className="formulario">
      <p className="ayuda">{ticket.descripcion || 'Sin descripción.'}</p>
      <div className="grupo-botones">
        <span className={`insignia ${CLASE_PRIORIDAD[ticket.prioridad]}`}>{ticket.prioridad}</span>
        <span className="insignia insignia-info">{titulo(ticket.estado)}</span>
        <span className="ayuda">Agente: {ticket.agente || 'sin asignar'}</span>
      </div>
      {siguientes.length > 0 && (
        <div className="grupo-botones" role="group" aria-label="Cambiar estado">
          {siguientes.map((e) => (
            <button key={e} type="button" className="btn btn-sm btn-secundario" onClick={() => accion(flujo.cambiarEstado(ticket.id, e), `Ticket movido a ${titulo(e).toLowerCase()}`)}>
              Pasar a {titulo(e).toLowerCase()}
            </button>
          ))}
        </div>
      )}
      {tieneRol('admin') && agentes && (
        <CampoSelect
          label="Asignar a"
          placeholder="Selecciona un agente"
          opciones={agentes.datos.map((a) => ({ value: String(a.id), label: a.nombre }))}
          value={ticket.agente_id ? String(ticket.agente_id) : ''}
          onChange={(e) => e.target.value && accion(api.post(`/api/tickets/${ticket.id}/asignar`, { agente_id: Number(e.target.value) }), 'Ticket asignado')}
        />
      )}
      <h3 className="tarjeta-titulo">Comentarios</h3>
      <ul className="lista-datos">
        {comentarios.map((c) => (
          <li key={c.id} className="item-dato"><span className="item-dato-etiqueta">{c.usuario} · {fecha.format(new Date(c.fecha))}</span><span className="item-dato-valor">{c.texto}</span></li>
        ))}
        {comentarios.length === 0 && <li className="ayuda">Todavía no hay comentarios.</li>}
      </ul>
      {ticket.estado !== 'cerrado' && (
        <form className="grupo-botones" onSubmit={(e) => { e.preventDefault(); if (texto.trim()) accion(api.post(`/api/tickets/${ticket.id}/comentarios`, { texto }), 'Comentario agregado').then(() => setTexto('')); }}>
          <label className="sr-only" htmlFor="ticket-comentario">Nuevo comentario</label>
          <input id="ticket-comentario" className="input" placeholder={`Comentar como ${usuario?.nombre || 'agente'}`} value={texto} onChange={(e) => setTexto(e.target.value)} />
          <button type="submit" className="btn btn-primario btn-sm" disabled={!texto.trim()}>Comentar</button>
        </form>
      )}
      <h3 className="tarjeta-titulo">Historial</h3>
      <Historial items={historial} />
    </div>
  );
}

export function PaginaTickets() {
  const avisos = useAvisos();
  const [params, setParams] = useSearchParams();
  const tickets = useRecurso(ticketsApi, { nombre: 'Ticket', porPagina: 10 });
  const [vista, setVista] = useState('tablero');
  const [todos, setTodos] = useState([]);
  const [creando, setCreando] = useState(false);
  const [version, setVersion] = useState(0);
  const resumen = useDatos('/api/tickets-resumen', version) || {};
  const alertas = useDatos('/api/tickets-alertas', version) || [];
  const abierto = params.get('id') ? todos.find((t) => String(t.id) === params.get('id')) : null;

  const { recargar: recargarLista } = tickets;
  const recargar = useCallback(() => {
    ticketsApi.todos().then(setTodos).catch((err) => avisos.error(err.message));
    recargarLista();
    setVersion((v) => v + 1);
  }, [avisos, recargarLista]);

  useEffect(() => { ticketsApi.todos().then(setTodos).catch(() => setTodos([])); }, []);

  async function mover(ticket, estado) {
    try { await flujo.cambiarEstado(ticket.id, estado); avisos.exito(`Ticket #${ticket.id} movido a ${titulo(estado).toLowerCase()}`); recargar(); } catch (err) { avisos.error(err.message); }
  }
  const verTicket = (t) => setParams({ id: String(t.id) });

  return (
    <Pagina
      titulo="Mesa de ayuda"
      descripcion="Tickets de soporte: prioridad, asignación, seguimiento y tiempos de respuesta."
      acciones={<button type="button" className="btn btn-primario" onClick={() => setCreando(true)}>Nuevo ticket</button>}
    >
      <Metricas metricas={[
        { etiqueta: 'Tickets activos', valor: String(resumen.activos ?? '—'), icono: 'bandeja', tono: 'acento' },
        { etiqueta: 'Fuera de SLA', valor: String(resumen.fuera_sla ?? '—'), icono: 'alerta', tono: 'error' },
        { etiqueta: 'Resueltos', valor: String(resumen.resueltos ?? '—'), icono: 'check', tono: 'exito' },
        { etiqueta: 'Horas promedio para resolver', valor: resumen.horas_promedio_resolucion != null ? String(resumen.horas_promedio_resolucion).replace('.', ',') : '—', icono: 'calendario', tono: 'info' },
      ]} />

      <Seccion titulo="Requiere atención" subtitulo="Tickets activos fuera del SLA">
        <ListaPendientes items={alertas} vacio="Todos los tickets están dentro del SLA." />
      </Seccion>

      <Seccion
        titulo="Tickets"
        acciones={<Segmentado etiqueta="Vista" valor={vista} onCambio={setVista} opciones={[{ valor: 'tablero', etiqueta: 'Tablero' }, { valor: 'lista', etiqueta: 'Lista' }]} />}
      >
        {vista === 'tablero' ? (
          <Kanban
            etiqueta="Tablero de tickets"
            columnas={COLUMNAS}
            items={todos}
            siguientes={(t) => TRANSICIONES[t.estado]}
            onMover={mover}
            renderTarjeta={(t) => (
              <button type="button" className="kanban-tarjeta-cuerpo" onClick={() => verTicket(t)}>
                <span className="kanban-tarjeta-id">#{t.id}</span>
                <strong className="kanban-tarjeta-titulo">{t.titulo}</strong>
                <span className="kanban-tarjeta-meta">{t.agente || 'Sin asignar'}<span className={`insignia ${CLASE_PRIORIDAD[t.prioridad]}`}>{t.prioridad}</span></span>
              </button>
            )}
          />
        ) : (
          <TablaRecurso
            recurso={tickets}
            etiqueta="Lista de tickets"
            placeholderBusqueda="Buscar por título o solicitante"
            filtrosExtra={<CampoSelect label="Estado" className="tabla-recurso-filtro" placeholder="Todos los estados" opciones={COLUMNAS.map((c) => ({ value: c.estado, label: c.titulo }))} value={tickets.filtros.estado || ''} onChange={(e) => tickets.filtrar('estado', e.target.value)} />}
            columnas={[
              { clave: 'id', titulo: 'N.º', render: (t) => `#${t.id}` },
              { clave: 'titulo', titulo: 'Título', ordenable: true },
              { clave: 'solicitante', titulo: 'Solicitante' },
              { clave: 'prioridad', titulo: 'Prioridad', ordenable: true, render: (t) => <span className={`insignia ${CLASE_PRIORIDAD[t.prioridad]}`}>{t.prioridad}</span> },
              { clave: 'estado', titulo: 'Estado', render: (t) => titulo(t.estado) },
              { clave: 'agente', titulo: 'Agente', render: (t) => t.agente || 'Sin asignar' },
            ]}
            acciones={(t) => <button type="button" className="btn btn-sm btn-secundario" aria-label={`Ver ticket ${t.id}`} onClick={() => verTicket(t)}>Ver</button>}
          />
        )}
      </Seccion>

      <Dialogo abierto={creando} titulo="Nuevo ticket" onCerrar={() => setCreando(false)}>
        {creando && <NuevoTicket onCancelar={() => setCreando(false)} onGuardar={async (v) => { await tickets.crear(v); setCreando(false); recargar(); }} />}
      </Dialogo>
      <Dialogo abierto={Boolean(abierto)} ancho="amplio" titulo={abierto ? `#${abierto.id} · ${abierto.titulo}` : ''} descripcion={abierto?.solicitante} onCerrar={() => setParams({})}>
        {abierto && <DetalleTicket ticket={abierto} onCambio={recargar} />}
      </Dialogo>
    </Pagina>
  );
}

// Tarjeta para el tablero de Inicio: alertas de SLA.
export function InicioTickets() {
  const alertas = useDatos('/api/tickets-alertas', 0) || [];
  return (
    <Seccion titulo="Requiere atención" subtitulo="Mesa de ayuda · tickets fuera de SLA">
      <ListaPendientes items={alertas} vacio="Todos los tickets están dentro del SLA." />
    </Seccion>
  );
}

export default {
  id: 'tickets',
  rutas: [{ path: '/tickets', element: <PaginaTickets /> }],
  navegacion: { grupo: 'Soporte', enlaces: [{ to: '/tickets', etiqueta: 'Mesa de ayuda', icono: 'bandeja' }] },
  inicio: InicioTickets,
};

import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { Agenda } from '../../components/layout/Agenda.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { useAvisos } from '../../components/app/Interaccion.jsx';
import { useFormulario } from '../../hooks/useFormulario.js';
import { api, recursoApi, flujoApi } from '../../services/api.js';

// Módulo citas (catálogo de Castor): agenda por profesional con reserva, cambio de estado
// y huecos libres. Backend: backend/src/modulos/citas/index.js (sin traslapes, 409 si choca).
const profesionalesApi = recursoApi('/api/profesionales');
const citasApi = recursoApi('/api/citas');
const flujo = flujoApi('/api/citas');
const pad = (n) => String(n).padStart(2, '0');
const hoy = () => { const d = new Date(); return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`; };
const sumar = (fecha, dias) => { const [a, m, d] = fecha.split('-').map(Number); const x = new Date(a, m - 1, d + dias); return `${x.getFullYear()}-${pad(x.getMonth() + 1)}-${pad(x.getDate())}`; };
const lunes = (fecha) => { const [a, m, d] = fecha.split('-').map(Number); return sumar(fecha, -((new Date(a, m - 1, d).getDay() + 6) % 7)); };
const TONOS = { confirmada: 'acento', atendida: 'exito', cancelada: 'neutro', no_asistio: 'error' };
const ESTADOS = { atendida: 'Atendida', cancelada: 'Cancelada', no_asistio: 'No asistió' };

function FormularioCita({ inicial, onGuardar, onCancelar }) {
  const f = useFormulario({
    inicial,
    validar: (v) => ({ cliente: !v.cliente.trim() ? 'Escribe el nombre del cliente' : null, fin: v.fin <= v.inicio ? 'Debe ser posterior al inicio' : null }),
  });
  const campo = (id, etiqueta, tipo = 'text', requerido = false) => (
    <div className="campo">
      <label className="etiqueta" htmlFor={`cita-${id}`}>{etiqueta}{requerido && <span className="campo-requerido" aria-hidden="true">*</span>}</label>
      <input id={`cita-${id}`} type={tipo} className="input" value={f.valores[id]} onChange={f.cambiar(id)} aria-invalid={Boolean(f.errores[id])} aria-describedby={f.errores[id] ? `cita-${id}-error` : undefined} />
      {f.errores[id] && <span id={`cita-${id}-error`} className="mensaje-error" role="alert">{f.errores[id]}</span>}
    </div>
  );
  return (
    <form className="formulario" noValidate onSubmit={f.enviar(onGuardar)}>
      <div className="rejilla rejilla-2">{campo('cliente', 'Cliente', 'text', true)}{campo('telefono', 'Teléfono', 'tel')}</div>
      <div className="rejilla rejilla-2">{campo('inicio', 'Inicio', 'datetime-local', true)}{campo('fin', 'Fin', 'datetime-local', true)}</div>
      {campo('motivo', 'Motivo')}
      <div className="tarjeta-pie">
        <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>
        <button type="submit" className="btn btn-primario" disabled={f.enviando}>Reservar</button>
      </div>
    </form>
  );
}

export function PaginaAgenda() {
  const avisos = useAvisos();
  const [profesionales, setProfesionales] = useState([]);
  const [profesional, setProfesional] = useState('');
  const [fecha, setFecha] = useState(hoy());
  const [vista, setVista] = useState('dia');
  const [citas, setCitas] = useState([]);
  const [reserva, setReserva] = useState(null);
  const [detalle, setDetalle] = useState(null);

  useEffect(() => {
    profesionalesApi.todos().then((lista) => {
      setProfesionales(lista.filter((p) => p.activo));
      if (lista[0]) setProfesional((actual) => actual || String(lista[0].id));
    }).catch((err) => avisos.error(err.message));
  }, [avisos]);

  const [desde, hasta] = vista === 'semana' ? [lunes(fecha), sumar(lunes(fecha), 6)] : [fecha, fecha];
  const cargar = useCallback(() => {
    if (!profesional) return;
    api.get(`/api/citas?desde=${desde}&hasta=${hasta}&profesional_id=${profesional}`)
      .then((r) => setCitas(r.datos))
      .catch((err) => avisos.error(err.message));
  }, [profesional, desde, hasta, avisos]);
  useEffect(() => { cargar(); }, [cargar]);

  const eventos = useMemo(() => citas.filter((c) => c.estado !== 'cancelada').map((c) => ({
    id: c.id, inicio: c.inicio, fin: c.fin, titulo: c.cliente, detalle: c.motivo || ESTADOS[c.estado], tono: TONOS[c.estado],
  })), [citas]);

  async function cambiarEstado(cita, estado) {
    try { await flujo.cambiarEstado(cita.id, estado); avisos.exito(`Cita marcada como ${ESTADOS[estado].toLowerCase()}`); setDetalle(null); cargar(); } catch (err) { avisos.error(err.message); }
  }

  const deHoy = citas.filter((c) => c.inicio.startsWith(hoy()));
  return (
    <Pagina titulo="Agenda" descripcion="Citas por profesional, con los huecos libres a la vista.">
      <Metricas metricas={[
        { etiqueta: 'Citas en la vista', valor: String(eventos.length), icono: 'calendario', tono: 'acento' },
        { etiqueta: 'Hoy', valor: String(deHoy.filter((c) => c.estado === 'confirmada').length), icono: 'usuario', tono: 'info' },
        { etiqueta: 'Atendidas', valor: String(citas.filter((c) => c.estado === 'atendida').length), icono: 'check', tono: 'exito' },
        { etiqueta: 'No asistieron', valor: String(citas.filter((c) => c.estado === 'no_asistio').length), icono: 'alerta', tono: 'error' },
      ]} />
      <Seccion
        titulo="Citas"
        acciones={<CampoSelect label="Profesional" className="tabla-recurso-filtro" placeholder={null} opciones={profesionales.map((p) => ({ value: String(p.id), label: `${p.nombre}${p.especialidad ? ` · ${p.especialidad}` : ''}` }))} value={profesional} onChange={(e) => setProfesional(e.target.value)} />}
      >
        <Agenda
          eventos={eventos}
          fecha={fecha}
          vista={vista}
          onCambiarFecha={setFecha}
          onCambiarVista={setVista}
          onElegirHueco={(inicio, fin) => setReserva({ cliente: '', telefono: '', motivo: '', inicio, fin })}
        />
        {citas.length > 0 && (
          <ul className="lista-datos">
            {citas.map((c) => (
              <li key={c.id} className="item-dato">
                <span className="item-dato-etiqueta">{c.inicio.replace('T', ' ')} · {ESTADOS[c.estado] || 'Confirmada'}</span>
                <span className="item-dato-valor">
                  {c.cliente}
                  {c.estado === 'confirmada' && <button type="button" className="btn btn-sm btn-fantasma" aria-label={`Gestionar cita de ${c.cliente}`} onClick={() => setDetalle(c)}>Gestionar</button>}
                </span>
              </li>
            ))}
          </ul>
        )}
      </Seccion>

      <Dialogo abierto={reserva !== null} titulo="Reservar cita" descripcion={profesionales.find((p) => String(p.id) === profesional)?.nombre} onCerrar={() => setReserva(null)}>
        {reserva && (
          <FormularioCita
            inicial={reserva}
            onCancelar={() => setReserva(null)}
            onGuardar={async (v) => { await citasApi.crear({ ...v, profesional_id: Number(profesional) }); avisos.exito('Cita reservada'); setReserva(null); cargar(); }}
          />
        )}
      </Dialogo>
      <Dialogo abierto={detalle !== null} titulo={detalle ? `Cita de ${detalle.cliente}` : ''} descripcion={detalle ? `${detalle.inicio.replace('T', ' ')} – ${detalle.fin.slice(11)}` : ''} onCerrar={() => setDetalle(null)}>
        {detalle && (
          <div className="grupo-botones" role="group" aria-label="Cambiar estado de la cita">
            <button type="button" className="btn btn-primario" onClick={() => cambiarEstado(detalle, 'atendida')}>Marcar atendida</button>
            <button type="button" className="btn btn-secundario" onClick={() => cambiarEstado(detalle, 'no_asistio')}>No asistió</button>
            <button type="button" className="btn btn-peligro" onClick={() => cambiarEstado(detalle, 'cancelada')}>Cancelar cita</button>
          </div>
        )}
      </Dialogo>
    </Pagina>
  );
}

export default {
  id: 'citas',
  rutas: [{ path: '/agenda', element: <PaginaAgenda /> }],
  navegacion: { grupo: 'Agenda', enlaces: [{ to: '/agenda', etiqueta: 'Agenda', icono: 'calendario' }] },
};

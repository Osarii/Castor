import React, { useState } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { NavPatrones } from '../../components/layout/NavPatrones.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { Agenda } from '../../components/layout/Agenda.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { useAvisos } from '../../components/app/Interaccion.jsx';
import { useFormulario } from '../../hooks/useFormulario.js';

// Patrón de reservas: agenda por profesional (día y semana) con huecos libres y reserva sin traslapes.
// En una app real el backend valida con sinTraslapes (lib/agenda.js) y responde 409 si el horario choca;
// el formulario muestra ese error en el campo. Aquí la validación se hace en memoria.

const PROFESIONALES = [
  { value: '1', label: 'Dra. Paula Céspedes · Odontología' },
  { value: '2', label: 'Dr. Andrés Solís · Medicina general' },
];
const pad = (n) => String(n).padStart(2, '0');
const hoy = () => { const d = new Date(); return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`; };
const HOY = hoy();

const INICIALES = [
  { id: 1, profesional: '1', titulo: 'Laura Jiménez', detalle: 'Limpieza', inicio: `${HOY}T08:30`, fin: `${HOY}T09:30`, tono: 'acento' },
  { id: 2, profesional: '1', titulo: 'Carlos Vega', detalle: 'Revisión', inicio: `${HOY}T11:00`, fin: `${HOY}T11:30`, tono: 'info' },
  { id: 3, profesional: '1', titulo: 'María Solano', detalle: 'Extracción', inicio: `${HOY}T14:00`, fin: `${HOY}T15:00`, tono: 'aviso' },
  { id: 4, profesional: '2', titulo: 'Jorge Brenes', detalle: 'Control', inicio: `${HOY}T09:00`, fin: `${HOY}T09:30`, tono: 'exito' },
];

export default function PatronAgenda() {
  const avisos = useAvisos();
  const [citas, setCitas] = useState(INICIALES);
  const [profesional, setProfesional] = useState('1');
  const [fecha, setFecha] = useState(HOY);
  const [vista, setVista] = useState('dia');
  const [reserva, setReserva] = useState(null);
  const f = useFormulario({
    inicial: { paciente: '', inicio: '', fin: '' },
    validar: (v) => ({
      paciente: !v.paciente.trim() ? 'Escribe el nombre del paciente' : null,
      fin: v.fin <= v.inicio ? 'Debe ser posterior al inicio' : null,
    }),
  });

  function abrir(inicio, fin) {
    f.reiniciar({ paciente: '', inicio, fin });
    setReserva({ inicio, fin });
  }

  const guardar = f.enviar(async (v) => {
    const choque = citas.find((c) => c.profesional === profesional && c.inicio < v.fin && c.fin > v.inicio);
    if (choque) {
      const err = new Error('Ese horario ya está ocupado');
      err.campos = { inicio: `Choca con ${choque.titulo} (${choque.inicio.slice(11)}–${choque.fin.slice(11)})` };
      throw err;
    }
    setCitas((lista) => [...lista, { id: Date.now(), profesional, titulo: v.paciente.trim(), detalle: 'Nueva cita', inicio: v.inicio, fin: v.fin, tono: 'acento' }]);
    avisos.exito('Cita reservada');
    setReserva(null);
  });

  return (
    <Pagina titulo="Agenda" descripcion="Patrón de reservas: horario por profesional, huecos libres visibles y reservas sin traslapes.">
      <NavPatrones />

      <Seccion
        titulo="Citas"
        acciones={<CampoSelect label="Profesional" className="tabla-recurso-filtro" placeholder={null} opciones={PROFESIONALES} value={profesional} onChange={(e) => setProfesional(e.target.value)} />}
      >
        <Agenda
          eventos={citas.filter((c) => c.profesional === profesional)}
          fecha={fecha}
          vista={vista}
          onCambiarFecha={setFecha}
          onCambiarVista={setVista}
          onElegirHueco={abrir}
        />
      </Seccion>

      <Dialogo abierto={reserva !== null} titulo="Reservar cita" descripcion={PROFESIONALES.find((p) => p.value === profesional)?.label} onCerrar={() => setReserva(null)}>
        <form className="formulario" onSubmit={guardar} noValidate>
          <div className="campo">
            <label className="etiqueta" htmlFor="reserva-paciente">Paciente<span className="campo-requerido" aria-hidden="true">*</span></label>
            <input id="reserva-paciente" className="input" value={f.valores.paciente} onChange={f.cambiar('paciente')} aria-invalid={Boolean(f.errores.paciente)} aria-describedby={f.errores.paciente ? 'reserva-paciente-error' : undefined} />
            {f.errores.paciente && <span id="reserva-paciente-error" className="mensaje-error" role="alert">{f.errores.paciente}</span>}
          </div>
          <div className="rejilla rejilla-2">
            <div className="campo">
              <label className="etiqueta" htmlFor="reserva-inicio">Inicio</label>
              <input id="reserva-inicio" type="datetime-local" className="input" value={f.valores.inicio} onChange={f.cambiar('inicio')} aria-invalid={Boolean(f.errores.inicio)} aria-describedby={f.errores.inicio ? 'reserva-inicio-error' : undefined} />
              {f.errores.inicio && <span id="reserva-inicio-error" className="mensaje-error" role="alert">{f.errores.inicio}</span>}
            </div>
            <div className="campo">
              <label className="etiqueta" htmlFor="reserva-fin">Fin</label>
              <input id="reserva-fin" type="datetime-local" className="input" value={f.valores.fin} onChange={f.cambiar('fin')} aria-invalid={Boolean(f.errores.fin)} aria-describedby={f.errores.fin ? 'reserva-fin-error' : undefined} />
              {f.errores.fin && <span id="reserva-fin-error" className="mensaje-error" role="alert">{f.errores.fin}</span>}
            </div>
          </div>
          <div className="tarjeta-pie">
            <button type="button" className="btn btn-secundario" onClick={() => setReserva(null)}>Cancelar</button>
            <button type="submit" className="btn btn-primario" disabled={f.enviando}>Reservar</button>
          </div>
        </form>
      </Dialogo>
    </Pagina>
  );
}

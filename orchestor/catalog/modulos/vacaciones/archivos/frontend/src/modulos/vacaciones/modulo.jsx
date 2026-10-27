import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { ListaPendientes } from '../../components/layout/ListaPendientes.jsx';
import { TablaRecurso } from '../../components/layout/TablaRecurso.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { Agenda } from '../../components/layout/Agenda.jsx';
import { Historial } from '../../components/layout/Historial.jsx';
import { useAvisos, useConfirmar } from '../../components/app/Interaccion.jsx';
import { useSesion } from '../../components/app/Sesion.jsx';
import { useRecurso } from '../../hooks/useRecurso.js';
import { useFormulario } from '../../hooks/useFormulario.js';
import { api, recursoApi, flujoApi } from '../../services/api.js';

// Módulo vacaciones (catálogo de Castor): gestión de ausencias, cálculo de saldo legal
// de vacaciones (12 días por cada 50 semanas), solicitudes sin traslapes y agenda (idea 6 del PDF).
const colaboradoresApi = recursoApi('/api/colaboradores');
const solicitudesApi = recursoApi('/api/solicitudes');
const flujo = flujoApi('/api/solicitudes');

const TIPOS = [
  { value: 'vacaciones', label: 'Vacaciones' },
  { value: 'permiso_con_goce', label: 'Permiso con goce de salario' },
  { value: 'permiso_sin_goce', label: 'Permiso sin goce de salario' },
  { value: 'incapacidad', label: 'Incapacidad médica' },
];

const ESTADOS = [
  { value: 'pendiente', label: 'Pendiente' },
  { value: 'aprobada', label: 'Aprobada' },
  { value: 'rechazada', label: 'Rechazada' },
  { value: 'cancelada', label: 'Cancelada' },
];

const CLASE_ESTADO = {
  pendiente: 'insignia-aviso',
  aprobada: 'insignia-exito',
  rechazada: 'insignia-error',
  cancelada: 'insignia-neutra',
};

function titulo(texto = '') {
  return texto ? texto.charAt(0).toUpperCase() + texto.slice(1).replace(/_/g, ' ') : '';
}

function hoyIsoLocal(d = new Date()) {
  const anio = d.getFullYear();
  const mes = String(d.getMonth() + 1).padStart(2, '0');
  const dia = String(d.getDate()).padStart(2, '0');
  return `${anio}-${mes}-${dia}`;
}

// Cálculo de días hábiles en vivo (excluyendo sábados y domingos en UTC)
export function calcularDiasHabiles(fechaInicio, fechaFin) {
  if (!fechaInicio || !fechaFin || fechaInicio > fechaFin) return 0;
  const fInicio = new Date(fechaInicio + 'T00:00:00Z');
  const fFin = new Date(fechaFin + 'T00:00:00Z');
  let dias = 0;
  const cur = new Date(fInicio);
  while (cur <= fFin) {
    const d = cur.getUTCDay();
    if (d !== 0 && d !== 6) dias++;
    cur.setUTCDate(cur.getUTCDate() + 1);
  }
  return dias;
}

function useDatos(ruta, dependencia) {
  const [datos, setDatos] = useState(null);
  useEffect(() => {
    let vigente = true;
    if (ruta) {
      api.get(ruta)
        .then((d) => { if (vigente) setDatos(d); })
        .catch(() => { if (vigente) setDatos(null); });
    }
    return () => { vigente = false; };
  }, [ruta, dependencia]);
  return datos;
}

function FormularioSolicitud({ onGuardar, onCancelar, saldoDisponible = 0 }) {
  const hoy = hoyIsoLocal();
  const [tipo, setTipo] = useState('vacaciones');
  const [fechaInicio, setFechaInicio] = useState(hoy);
  const [fechaFin, setFechaFin] = useState(hoy);
  const [motivo, setMotivo] = useState('');
  const [errorLocal, setErrorLocal] = useState(null);

  const diasHabiles = useMemo(() => calcularDiasHabiles(fechaInicio, fechaFin), [fechaInicio, fechaFin]);

  async function enviar(e) {
    e.preventDefault();
    if (fechaFin < fechaInicio) {
      setErrorLocal('La fecha de fin debe ser igual o posterior a la de inicio');
      return;
    }
    if (diasHabiles <= 0) {
      setErrorLocal('El rango seleccionado no incluye días hábiles (lunes a viernes)');
      return;
    }
    if (tipo === 'vacaciones' && diasHabiles > saldoDisponible) {
      setErrorLocal(`Saldo insuficiente: dispones de ${saldoDisponible} días y solicitas ${diasHabiles}`);
      return;
    }
    setErrorLocal(null);
    await onGuardar({
      tipo,
      fecha_inicio: fechaInicio,
      fecha_fin: fechaFin,
      motivo: motivo.trim() || null,
    });
  }

  return (
    <form className="formulario" onSubmit={enviar}>
      {errorLocal && <div className="mensaje-error" role="alert">{errorLocal}</div>}

      <CampoSelect
        label="Tipo de ausencia"
        id="sol-tipo"
        required
        opciones={TIPOS}
        value={tipo}
        onChange={(e) => setTipo(e.target.value)}
      />

      <div className="rejilla rejilla-2">
        <div className="campo">
          <label className="etiqueta" htmlFor="sol-inicio">Fecha de inicio<span className="campo-requerido" aria-hidden="true">*</span></label>
          <input
            id="sol-inicio"
            type="date"
            className="input"
            value={fechaInicio}
            onChange={(e) => setFechaInicio(e.target.value)}
            required
          />
        </div>
        <div className="campo">
          <label className="etiqueta" htmlFor="sol-fin">Fecha de fin<span className="campo-requerido" aria-hidden="true">*</span></label>
          <input
            id="sol-fin"
            type="date"
            className="input"
            value={fechaFin}
            onChange={(e) => setFechaFin(e.target.value)}
            required
          />
        </div>
      </div>

      <div className="tarjeta">
        <span className="item-dato-etiqueta">Cálculo de días hábiles</span>
        <strong className="item-dato-valor">{diasHabiles} {diasHabiles === 1 ? 'día hábil' : 'días hábiles'}</strong>
        <span className="ayuda">Se calculan de lunes a viernes, sin sábados ni domingos.</span>
      </div>

      <div className="campo">
        <label className="etiqueta" htmlFor="sol-motivo">Motivo o justificación</label>
        <textarea
          id="sol-motivo"
          className="input"
          rows={3}
          placeholder="Describe brevemente la razón de la solicitud"
          value={motivo}
          onChange={(e) => setMotivo(e.target.value)}
        />
      </div>

      <div className="tarjeta-pie">
        <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>
        <button type="submit" className="btn btn-primario">Enviar solicitud</button>
      </div>
    </form>
  );
}

export function PaginaVacaciones() {
  const avisos = useAvisos();
  const confirmar = useConfirmar();
  const { tieneRol } = useSesion();

  const [version, setVersion] = useState(0);
  const [creando, setCreando] = useState(false);
  const [rechazandoId, setRechazandoId] = useState(null);
  const [notaRechazo, setNotaRechazo] = useState('');
  const [fechaAgenda, setFechaAgenda] = useState(hoyIsoLocal());
  const [vistaAgenda, setVistaAgenda] = useState('semana');

  const solicitudes = useRecurso(solicitudesApi, { nombre: 'Solicitud', porPagina: 15 });
  const resumen = useDatos('/api/vacaciones-resumen', version) || {};
  const alertas = useDatos(tieneRol('admin') ? '/api/vacaciones-alertas' : null, version) || [];
  const todasAprobadas = useDatos('/api/solicitudes?todos=1&estado=aprobada', version) || { datos: [] };

  const { recargar: recargarRecurso } = solicitudes;
  const recargar = useCallback(() => {
    recargarRecurso();
    setVersion((v) => v + 1);
  }, [recargarRecurso]);

  async function aprobarSolicitud(s) {
    if (await confirmar({
      titulo: `¿Aprobar solicitud de ${s.colaborador}?`,
      mensaje: `Periodo: ${s.fecha_inicio} al ${s.fecha_fin} (${s.dias_habiles} días hábiles de ${titulo(s.tipo)}).`,
    })) {
      try {
        await api.post(`/api/solicitudes/${s.id}/estado`, { estado: 'aprobada' });
        avisos.exito('Solicitud aprobada correctamente');
        recargar();
      } catch (err) {
        avisos.error(err.message);
      }
    }
  }

  async function confirmarRechazo(e) {
    e.preventDefault();
    if (!notaRechazo.trim()) {
      avisos.error('Escribe el motivo del rechazo');
      return;
    }
    try {
      await api.post(`/api/solicitudes/${rechazandoId}/estado`, { estado: 'rechazada', nota: notaRechazo.trim() });
      avisos.exito('Solicitud rechazada');
      setRechazandoId(null);
      setNotaRechazo('');
      recargar();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  async function cancelarSolicitud(s) {
    if (await confirmar({
      titulo: '¿Cancelar esta solicitud?',
      mensaje: 'La solicitud se marcará como cancelada y quedará registrada en el historial.',
      peligro: true,
    })) {
      try {
        await api.post(`/api/solicitudes/${s.id}/estado`, { estado: 'cancelada' });
        avisos.exito('Solicitud cancelada');
        recargar();
      } catch (err) {
        avisos.error(err.message);
      }
    }
  }

  // Eventos para el componente Agenda en vista de equipo:
  // Agenda agrupa eventos por fecha de inicio, por lo que expandimos cada ausencia
  // en un evento individual para cada uno de sus días hábiles (lunes a viernes).
  const eventosAgenda = useMemo(() => {
    const lista = [];
    for (const s of todasAprobadas.datos || []) {
      if (!s.fecha_inicio || !s.fecha_fin) continue;
      const cur = new Date(s.fecha_inicio + 'T00:00:00Z');
      const fin = new Date(s.fecha_fin + 'T00:00:00Z');
      while (cur <= fin) {
        const diaSem = cur.getUTCDay(); // 0 = Domingo, 6 = Sábado
        if (diaSem !== 0 && diaSem !== 6) {
          const diaIso = cur.toISOString().slice(0, 10);
          lista.push({
            id: `${s.id}-${diaIso}`,
            inicio: `${diaIso}T08:00`,
            fin: `${diaIso}T17:00`,
            titulo: `${s.colaborador}: ${titulo(s.tipo)}`,
            detalle: `${s.dias_habiles} días hábiles`,
            tono: s.tipo === 'vacaciones' ? 'acento' : s.tipo === 'incapacidad' ? 'error' : 'info',
          });
        }
        cur.setUTCDate(cur.getUTCDate() + 1);
      }
    }
    return lista;
  }, [todasAprobadas]);

  return (
    <Pagina
      titulo="Vacaciones y permisos"
      descripcion="Control de ausencias laborales, cálculo de saldo legal y calendario del equipo."
      acciones={
        <button type="button" className="btn btn-primario" onClick={() => setCreando(true)}>
          Solicitar ausencia
        </button>
      }
    >
      <Metricas metricas={[
        { etiqueta: 'Pendientes de aprobación', valor: String(resumen.pendientes || 0), icono: 'calendario', tono: (resumen.pendientes || 0) > 0 ? 'aviso' : 'neutro' },
        { etiqueta: 'Ausentes hoy', valor: String(resumen.ausentes_hoy || 0), icono: 'usuarios', tono: 'info' },
        { etiqueta: 'Días aprobados del mes', valor: String(resumen.dias_aprobados_mes || 0), icono: 'check', tono: 'exito' },
        { etiqueta: 'Mi saldo disponible', valor: `${resumen.mi_saldo ?? '—'} días`, icono: 'sol', tono: 'acento' },
      ]} />

      {tieneRol('admin') && (
        <Seccion titulo="Requiere atención" subtitulo="Solicitudes de ausencia pendientes con más de 2 días">
          <ListaPendientes items={alertas} vacio="No hay solicitudes pendientes con retraso de aprobación." />
        </Seccion>
      )}

      {tieneRol('admin') && (
        <Seccion titulo="Calendario de ausencias del equipo" subtitulo="Permisos y vacaciones aprobadas">
          <Agenda
            eventos={eventosAgenda}
            fecha={fechaAgenda}
            vista={vistaAgenda}
            onCambiarFecha={setFechaAgenda}
            onCambiarVista={setVistaAgenda}
          />
        </Seccion>
      )}

      <Seccion titulo={tieneRol('admin') ? 'Todas las solicitudes' : 'Mis solicitudes de ausencia'}>
        <TablaRecurso
          recurso={solicitudes}
          etiqueta="Lista de solicitudes de ausencia"
          placeholderBusqueda="Buscar por colaborador o motivo"
          filtrosExtra={
            <CampoSelect
              label="Estado"
              className="tabla-recurso-filtro"
              placeholder="Todos los estados"
              opciones={ESTADOS}
              value={solicitudes.filtros.estado || ''}
              onChange={(e) => solicitudes.filtrar('estado', e.target.value)}
            />
          }
          columnas={[
            { clave: 'colaborador', titulo: 'Colaborador' },
            { clave: 'tipo', titulo: 'Tipo', render: (s) => titulo(s.tipo) },
            { clave: 'fecha_inicio', titulo: 'Desde', ordenable: true },
            { clave: 'fecha_fin', titulo: 'Hasta' },
            { clave: 'dias_habiles', titulo: 'Días hábiles', render: (s) => `${s.dias_habiles} d` },
            { clave: 'estado', titulo: 'Estado', render: (s) => <span className={`insignia ${CLASE_ESTADO[s.estado] || 'insignia-info'}`}>{titulo(s.estado)}</span> },
            { clave: 'motivo', titulo: 'Motivo', render: (s) => s.motivo || '—' },
          ]}
          acciones={(s) => (
            <div className="grupo-botones" role="group" aria-label={`Acciones para solicitud ${s.id}`}>
              {tieneRol('admin') && s.estado === 'pendiente' && (
                <>
                  <button type="button" className="btn btn-sm btn-primario" onClick={() => aprobarSolicitud(s)}>
                    Aprobar
                  </button>
                  <button type="button" className="btn btn-sm btn-peligro" onClick={() => setRechazandoId(s.id)}>
                    Rechazar
                  </button>
                </>
              )}
              {['pendiente', 'aprobada'].includes(s.estado) && (
                <button type="button" className="btn btn-sm btn-secundario" onClick={() => cancelarSolicitud(s)}>
                  Cancelar
                </button>
              )}
            </div>
          )}
        />
      </Seccion>

      <Dialogo abierto={creando} titulo="Nueva solicitud de ausencia" onCerrar={() => setCreando(false)}>
        {creando && (
          <FormularioSolicitud
            saldoDisponible={resumen.mi_saldo || 0}
            onCancelar={() => setCreando(false)}
            onGuardar={async (valores) => {
              await api.post('/api/solicitudes', valores);
              avisos.exito('Solicitud enviada a la jefatura');
              setCreando(false);
              recargar();
            }}
          />
        )}
      </Dialogo>

      <Dialogo abierto={Boolean(rechazandoId)} titulo="Rechazar solicitud" onCerrar={() => setRechazandoId(null)}>
        {Boolean(rechazandoId) && (
          <form className="formulario" onSubmit={confirmarRechazo}>
            <div className="campo">
              <label className="etiqueta" htmlFor="motivo-rechazo">
                Motivo del rechazo<span className="campo-requerido" aria-hidden="true">*</span>
              </label>
              <textarea
                id="motivo-rechazo"
                className="input"
                rows={3}
                placeholder="Indica la razón a la persona colaboradora"
                value={notaRechazo}
                onChange={(e) => setNotaRechazo(e.target.value)}
                required
              />
            </div>
            <div className="tarjeta-pie">
              <button type="button" className="btn btn-secundario" onClick={() => setRechazandoId(null)}>
                Volver
              </button>
              <button type="submit" className="btn btn-peligro-solido">
                Confirmar rechazo
              </button>
            </div>
          </form>
        )}
      </Dialogo>
    </Pagina>
  );
}

export function PaginaEquipo() {
  const colaboradores = useRecurso(colaboradoresApi, { nombre: 'Colaborador', porPagina: 15 });

  return (
    <Pagina
      titulo="Equipo de colaboradores"
      descripcion="Directorio de colaboradores, fechas de ingreso y saldos de vacaciones acumulados."
    >
      <Seccion titulo="Colaboradores">
        <TablaRecurso
          recurso={colaboradores}
          etiqueta="Lista de colaboradores"
          placeholderBusqueda="Buscar por nombre, puesto o departamento"
          columnas={[
            { clave: 'colaborador', titulo: 'Colaborador', ordenable: true },
            { clave: 'puesto', titulo: 'Puesto' },
            { clave: 'departamento', titulo: 'Departamento' },
            { clave: 'fecha_ingreso', titulo: 'Fecha de ingreso', ordenable: true },
            { clave: 'dias_anuales', titulo: 'Días anuales', render: (c) => `${c.dias_anuales} días` },
          ]}
        />
      </Seccion>
    </Pagina>
  );
}

// Tarjeta para Inicio: alertas de solicitudes pendientes (solo jefatura/administración)
export function InicioVacaciones() {
  const { tieneRol } = useSesion();
  const esAdmin = tieneRol('admin');
  const alertas = useDatos(esAdmin ? '/api/vacaciones-alertas' : null, 0) || [];
  if (!esAdmin) return null;
  return (
    <Seccion titulo="Requiere atención" subtitulo="Vacaciones · solicitudes pendientes de jefatura">
      <ListaPendientes items={alertas} vacio="No hay solicitudes de ausencia pendientes de resolución." />
    </Seccion>
  );
}

export default {
  id: 'vacaciones',
  rutas: [
    { path: '/vacaciones', element: <PaginaVacaciones /> },
    { path: '/vacaciones/equipo', element: <PaginaEquipo /> },
  ],
  navegacion: {
    grupo: 'Equipo',
    enlaces: [
      { to: '/vacaciones', etiqueta: 'Vacaciones', icono: 'calendario' },
      { to: '/vacaciones/equipo', etiqueta: 'Colaboradores', icono: 'usuarios', roles: ['admin'] },
    ],
  },
  inicio: InicioVacaciones,
};

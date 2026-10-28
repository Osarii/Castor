import './crm.css';
import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { ListaPendientes } from '../../components/layout/ListaPendientes.jsx';
import { Segmentado } from '../../components/layout/Segmentado.jsx';
import { Kanban } from '../../components/layout/Kanban.jsx';
import { TablaRecurso } from '../../components/layout/TablaRecurso.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { Historial } from '../../components/layout/Historial.jsx';
import { useAvisos, useConfirmar } from '../../components/app/Interaccion.jsx';
import { useSesion } from '../../components/app/Sesion.jsx';
import { useRecurso } from '../../hooks/useRecurso.js';
import { useFormulario } from '../../hooks/useFormulario.js';
import { api, recursoApi, flujoApi } from '../../services/api.js';
import { formatearMoneda } from '../../lib/formato.js';

// Módulo CRM (catálogo de Castor): gestión comercial con pipeline kanban, empresas,
// contactos, tareas de seguimiento y alertas de inactividad (idea 3 del PDF).
const empresasApi = recursoApi('/api/empresas');
const contactosApi = recursoApi('/api/contactos');
const oportunidadesApi = recursoApi('/api/oportunidades');
const flujo = flujoApi('/api/oportunidades');

const ETAPAS = [
  { estado: 'prospecto', titulo: 'Prospecto', tono: 'info' },
  { estado: 'calificada', titulo: 'Calificada', tono: 'acento' },
  { estado: 'propuesta', titulo: 'Propuesta', tono: 'aviso' },
  { estado: 'negociacion', titulo: 'Negociación', tono: 'acento' },
  { estado: 'ganada', titulo: 'Ganada', tono: 'exito' },
  { estado: 'perdida', titulo: 'Perdida', tono: 'error' },
];

const TRANSICIONES = {
  prospecto: ['calificada', 'perdida'],
  calificada: ['propuesta', 'perdida'],
  propuesta: ['negociacion', 'perdida'],
  negociacion: ['ganada', 'perdida'],
  ganada: [],
  perdida: [],
};

const CLASE_ETAPA = {
  prospecto: 'insignia-info',
  calificada: 'insignia-info',
  propuesta: 'insignia-aviso',
  negociacion: 'insignia-aviso',
  ganada: 'insignia-exito',
  perdida: 'insignia-error',
};

function titulo(texto = '') {
  return texto ? texto.charAt(0).toUpperCase() + texto.slice(1).replace(/_/g, ' ') : '';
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

function NuevaOportunidad({ onGuardar, onCancelar }) {
  const empresas = useDatos('/api/empresas?todos=1', 0) || { datos: [] };
  const [empresaId, setEmpresaId] = useState('');
  const contactos = useDatos(empresaId ? `/api/contactos?todos=1&empresa_id=${empresaId}` : null, empresaId) || { datos: [] };

  const f = useFormulario({
    inicial: { titulo: '', empresa_id: '', contacto_id: '', monto: '', fecha_cierre: '' },
    validar: (v) => ({
      titulo: !v.titulo.trim() ? 'Escribe el título de la oportunidad' : null,
      empresa_id: !v.empresa_id ? 'Selecciona una empresa' : null,
    }),
  });

  return (
    <form
      className="formulario"
      noValidate
      onSubmit={f.enviar((v) => onGuardar({
        ...v,
        empresa_id: Number(v.empresa_id),
        contacto_id: v.contacto_id ? Number(v.contacto_id) : null,
        monto: Number(v.monto) || 0,
        fecha_cierre: v.fecha_cierre || null,
      }))}
    >
      <div className="campo">
        <label className="etiqueta" htmlFor="op-titulo">
          Título de la oportunidad<span className="campo-requerido" aria-hidden="true">*</span>
        </label>
        <input
          id="op-titulo"
          className="input"
          value={f.valores.titulo}
          onChange={f.cambiar('titulo')}
          placeholder="Ej. Renovación de plataforma de empaque"
          aria-invalid={Boolean(f.errores.titulo)}
          aria-describedby={f.errores.titulo ? 'op-titulo-error' : undefined}
        />
        {f.errores.titulo && <span id="op-titulo-error" className="mensaje-error" role="alert">{f.errores.titulo}</span>}
      </div>

      <div className="rejilla rejilla-2">
        <CampoSelect
          label="Empresa"
          id="op-empresa"
          required
          placeholder="Selecciona una empresa"
          opciones={empresas.datos.map((e) => ({ value: String(e.id), label: e.nombre }))}
          value={f.valores.empresa_id}
          onChange={(e) => {
            f.cambiar('empresa_id')(e);
            setEmpresaId(e.target.value);
          }}
          error={f.errores.empresa_id}
        />
        <CampoSelect
          label="Contacto (opcional)"
          id="op-contacto"
          placeholder="Selecciona un contacto"
          opciones={contactos.datos.map((c) => ({ value: String(c.id), label: `${c.nombre} (${c.puesto || 'Contacto'})` }))}
          value={f.valores.contacto_id}
          onChange={f.cambiar('contacto_id')}
        />
      </div>

      <div className="rejilla rejilla-2">
        <div className="campo">
          <label className="etiqueta" htmlFor="op-monto">Monto estimado (colones)</label>
          <input
            id="op-monto"
            type="number"
            min="0"
            className="input"
            value={f.valores.monto}
            onChange={f.cambiar('monto')}
            placeholder="0"
          />
        </div>
        <div className="campo">
          <label className="etiqueta" htmlFor="op-cierre">Fecha estimada de cierre</label>
          <input
            id="op-cierre"
            type="date"
            className="input"
            value={f.valores.fecha_cierre}
            onChange={f.cambiar('fecha_cierre')}
          />
        </div>
      </div>

      <div className="tarjeta-pie">
        <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>
        <button type="submit" className="btn btn-primario" disabled={f.enviando}>Crear oportunidad</button>
      </div>
    </form>
  );
}

function DetalleOportunidad({ oportunidad, onCambio }) {
  const avisos = useAvisos();
  const { tieneRol } = useSesion();
  const [version, setVersion] = useState(0);
  const [nuevaTarea, setNuevaTarea] = useState(false);
  const [tituloTarea, setTituloTarea] = useState('');
  const [vencimientoTarea, setVencimientoTarea] = useState('');

  const historial = useDatos(`/api/oportunidades/${oportunidad.id}/historial`, version) || [];
  const tareas = useDatos(`/api/oportunidades/${oportunidad.id}/tareas`, version) || [];
  const usuarios = useDatos('/api/usuarios?todos=1', 0) || { datos: [] };

  const siguientes = TRANSICIONES[oportunidad.estado] || [];

  async function cambiarEtapa(nueva) {
    try {
      await flujo.cambiarEstado(oportunidad.id, nueva);
      avisos.exito(`Oportunidad movida a ${titulo(nueva).toLowerCase()}`);
      onCambio();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  async function reasignar(nuevoId) {
    try {
      await api.post(`/api/oportunidades/${oportunidad.id}/responsable`, { responsable_id: Number(nuevoId) });
      avisos.exito('Responsable actualizado correctamente');
      onCambio();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  async function agregarTarea(e) {
    e.preventDefault();
    if (!tituloTarea.trim() || !vencimientoTarea) return;
    try {
      await api.post(`/api/oportunidades/${oportunidad.id}/tareas`, { titulo: tituloTarea.trim(), vencimiento: vencimientoTarea });
      avisos.exito('Tarea de seguimiento registrada');
      setTituloTarea('');
      setVencimientoTarea('');
      setNuevaTarea(false);
      setVersion((v) => v + 1);
      onCambio();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  async function alternarTarea(tarea) {
    const nuevo = tarea.estado === 'pendiente' ? 'hecha' : 'pendiente';
    try {
      await api.post(`/api/oportunidades/${oportunidad.id}/tareas/${tarea.id}/estado`, { estado: nuevo });
      avisos.info(`Tarea marcada como ${nuevo}`);
      setVersion((v) => v + 1);
      onCambio();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  return (
    <div className="formulario">
      <div className="rejilla rejilla-2">
        <div className="item-dato">
          <span className="item-dato-etiqueta">Empresa</span>
          <strong className="item-dato-valor">{oportunidad.empresa}</strong>
        </div>
        <div className="item-dato">
          <span className="item-dato-etiqueta">Monto estimado</span>
          <strong className="item-dato-valor">{formatearMoneda(oportunidad.monto)}</strong>
        </div>
        <div className="item-dato">
          <span className="item-dato-etiqueta">Contacto</span>
          <span className="item-dato-valor">{oportunidad.contacto || 'Sin contacto directo'}</span>
        </div>
        <div className="item-dato">
          <span className="item-dato-etiqueta">Etapa actual</span>
          <span className={`insignia ${CLASE_ETAPA[oportunidad.estado] || 'insignia-info'}`}>{titulo(oportunidad.estado)}</span>
        </div>
      </div>

      {siguientes.length > 0 && (
        <div className="grupo-botones" role="group" aria-label="Cambiar etapa">
          {siguientes.map((etapa) => (
            <button
              key={etapa}
              type="button"
              className={`btn btn-sm ${etapa === 'ganada' ? 'btn-primario' : etapa === 'perdida' ? 'btn-peligro' : 'btn-secundario'}`}
              onClick={() => cambiarEtapa(etapa)}
            >
              Mover a {titulo(etapa).toLowerCase()}
            </button>
          ))}
        </div>
      )}

      {tieneRol('admin') && usuarios.datos.length > 0 && (
        <CampoSelect
          label="Reasignar responsable comercial"
          placeholder="Selecciona un usuario"
          opciones={usuarios.datos.map((u) => ({ value: String(u.id), label: `${u.nombre} (${u.rol})` }))}
          value={oportunidad.responsable_id ? String(oportunidad.responsable_id) : ''}
          onChange={(e) => e.target.value && reasignar(e.target.value)}
        />
      )}

      <h3 className="tarjeta-titulo">Tareas de seguimiento</h3>
      <ul className="lista-datos">
        {tareas.map((t) => (
          <li key={t.id} className="item-dato">
            <div>
              <strong className={t.estado === 'hecha' ? 'texto-tachado' : ''}>{t.titulo}</strong>
              <span className="ayuda"> · Vence: {t.vencimiento}</span>
            </div>
            <button
              type="button"
              className="btn btn-sm btn-secundario"
              onClick={() => alternarTarea(t)}
            >
              {t.estado === 'pendiente' ? 'Marcar hecha' : 'Reabrir'}
            </button>
          </li>
        ))}
        {tareas.length === 0 && <li className="ayuda">No hay tareas pendientes para esta oportunidad.</li>}
      </ul>

      {!['ganada', 'perdida'].includes(oportunidad.estado) && (
        nuevaTarea ? (
          <form className="formulario" onSubmit={agregarTarea}>
            <div className="rejilla rejilla-2">
              <input
                className="input"
                placeholder="Descripción de la tarea"
                value={tituloTarea}
                onChange={(e) => setTituloTarea(e.target.value)}
                required
              />
              <input
                type="date"
                className="input"
                value={vencimientoTarea}
                onChange={(e) => setVencimientoTarea(e.target.value)}
                required
              />
            </div>
            <div className="grupo-botones">
              <button type="submit" className="btn btn-primario btn-sm">Guardar tarea</button>
              <button type="button" className="btn btn-secundario btn-sm" onClick={() => setNuevaTarea(false)}>Cancelar</button>
            </div>
          </form>
        ) : (
          <div>
            <button type="button" className="btn btn-secundario btn-sm" onClick={() => setNuevaTarea(true)}>
              + Agregar tarea de seguimiento
            </button>
          </div>
        )
      )}

      <h3 className="tarjeta-titulo">Historial de la oportunidad</h3>
      <Historial items={historial} />
    </div>
  );
}

export function PaginaCrm() {
  const avisos = useAvisos();
  const [params, setParams] = useSearchParams();
  const [vista, setVista] = useState('tablero');
  const [creando, setCreando] = useState(false);
  const [version, setVersion] = useState(0);

  const oportunidades = useRecurso(oportunidadesApi, { nombre: 'Oportunidad', porPagina: 15 });
  const [todos, setTodos] = useState([]);

  const resumen = useDatos('/api/crm-resumen', version) || {};
  const alertas = useDatos('/api/crm-alertas', version) || [];
  const abierto = params.get('id') ? todos.find((o) => String(o.id) === params.get('id')) : null;

  const { recargar: recargarRecurso } = oportunidades;
  const recargar = useCallback(() => {
    oportunidadesApi.todos().then(setTodos).catch((err) => avisos.error(err.message));
    recargarRecurso();
    setVersion((v) => v + 1);
  }, [avisos, recargarRecurso]);

  useEffect(() => {
    oportunidadesApi.todos().then(setTodos).catch(() => setTodos([]));
  }, []);

  async function mover(item, nuevoEstado) {
    try {
      await flujo.cambiarEstado(item.id, nuevoEstado);
      avisos.exito(`Oportunidad movida a ${titulo(nuevoEstado).toLowerCase()}`);
      recargar();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  const verOportunidad = (op) => setParams({ id: String(op.id) });

  // Columnas dinámicas con monto total calculado por columna para el Kanban
  const columnasKanban = useMemo(() => {
    return ETAPAS.map((et) => {
      const itemsColumna = todos.filter((o) => o.estado === et.estado);
      const totalColumna = itemsColumna.reduce((sum, o) => sum + (Number(o.monto) || 0), 0);
      return {
        estado: et.estado,
        titulo: `${et.titulo} · ${formatearMoneda(totalColumna)}`,
        tono: et.tono,
      };
    });
  }, [todos]);

  return (
    <Pagina
      titulo="Gestión comercial"
      descripcion="Pipeline de ventas, seguimiento de clientes potenciales, oportunidades y tareas."
      acciones={<button type="button" className="btn btn-primario" onClick={() => setCreando(true)}>Nueva oportunidad</button>}
    >
      <Metricas metricas={[
        { etiqueta: 'Monto en pipeline', valor: formatearMoneda(resumen.monto_pipeline || 0), icono: 'grafico', tono: 'acento' },
        { etiqueta: 'Ganado del mes', valor: formatearMoneda(resumen.ganado_mes || 0), icono: 'check', tono: 'exito' },
        { etiqueta: 'Tasa de conversión', valor: `${resumen.porcentaje_conversion ?? Math.round((resumen.tasa_conversion || 0) * 100)} %`, icono: 'intercambio', tono: 'info' },
        { etiqueta: 'Tareas y alertas', valor: String(alertas.length), icono: 'alerta', tono: alertas.length > 0 ? 'error' : 'neutro' },
      ]} />

      <Seccion titulo="Requiere atención" subtitulo="Tareas comerciales vencidas y oportunidades inactivas">
        <ListaPendientes items={alertas} vacio="No hay alertas comerciales ni tareas vencidas." />
      </Seccion>

      <Seccion
        titulo="Oportunidades"
        acciones={<Segmentado etiqueta="Vista de oportunidades" valor={vista} onCambio={setVista} opciones={[{ valor: 'tablero', etiqueta: 'Tablero' }, { valor: 'lista', etiqueta: 'Lista' }]} />}
      >
        {vista === 'tablero' ? (
          <Kanban
            etiqueta="Tablero de oportunidades"
            columnas={columnasKanban}
            items={todos}
            siguientes={(op) => TRANSICIONES[op.estado] || []}
            onMover={mover}
            renderTarjeta={(op) => (
              <button type="button" className="kanban-tarjeta-cuerpo" onClick={() => verOportunidad(op)}>
                <strong className="kanban-tarjeta-titulo">{op.titulo}</strong>
                <span className="kanban-tarjeta-meta">
                  <span>{op.empresa}</span>
                  <span className="texto-acento">{formatearMoneda(op.monto)}</span>
                </span>
                <span className="ayuda">{op.responsable || 'Sin asignar'}</span>
              </button>
            )}
          />
        ) : (
          <TablaRecurso
            recurso={oportunidades}
            etiqueta="Lista de oportunidades"
            placeholderBusqueda="Buscar por título, empresa o contacto"
            filtrosExtra={
              <CampoSelect
                label="Etapa"
                className="tabla-recurso-filtro"
                placeholder="Todas las etapas"
                opciones={ETAPAS.map((e) => ({ value: e.estado, label: e.titulo }))}
                value={oportunidades.filtros.estado || ''}
                onChange={(e) => oportunidades.filtrar('estado', e.target.value)}
              />
            }
            columnas={[
              { clave: 'titulo', titulo: 'Título', ordenable: true },
              { clave: 'empresa', titulo: 'Empresa' },
              { clave: 'contacto', titulo: 'Contacto' },
              { clave: 'monto', titulo: 'Monto', ordenable: true, render: (o) => formatearMoneda(o.monto) },
              { clave: 'estado', titulo: 'Etapa', render: (o) => <span className={`insignia ${CLASE_ETAPA[o.estado] || 'insignia-info'}`}>{titulo(o.estado)}</span> },
              { clave: 'responsable', titulo: 'Responsable', render: (o) => o.responsable || 'Sin asignar' },
            ]}
            acciones={(o) => (
              <button
                type="button"
                className="btn btn-sm btn-secundario"
                aria-label={`Ver oportunidad ${o.titulo}`}
                onClick={() => verOportunidad(o)}
              >
                Ver
              </button>
            )}
          />
        )}
      </Seccion>

      <Dialogo abierto={creando} titulo="Nueva oportunidad" onCerrar={() => setCreando(false)}>
        {creando && (
          <NuevaOportunidad
            onCancelar={() => setCreando(false)}
            onGuardar={async (valores) => {
              await oportunidades.crear(valores);
              setCreando(false);
              recargar();
            }}
          />
        )}
      </Dialogo>

      <Dialogo
        abierto={Boolean(abierto)}
        ancho="amplio"
        titulo={abierto?.titulo || 'Detalle de la oportunidad'}
        descripcion={abierto?.empresa}
        onCerrar={() => setParams({})}
      >
        {abierto && <DetalleOportunidad oportunidad={abierto} onCambio={recargar} />}
      </Dialogo>
    </Pagina>
  );
}

export function PaginaEmpresas() {
  const [creandoEmpresa, setCreandoEmpresa] = useState(false);
  const [creandoContacto, setCreandoContacto] = useState(false);
  const empresas = useRecurso(empresasApi, { nombre: 'Empresa', porPagina: 10 });
  const contactos = useRecurso(contactosApi, { nombre: 'Contacto', porPagina: 10 });

  const fEmpresa = useFormulario({
    inicial: { nombre: '', identificacion: '', sector: '', ciudad: '', telefono: '', correo: '' },
    validar: (v) => ({ nombre: !v.nombre.trim() ? 'Escribe el nombre de la empresa' : null }),
  });

  const fContacto = useFormulario({
    inicial: { empresa_id: '', nombre: '', puesto: '', correo: '', telefono: '' },
    validar: (v) => ({
      empresa_id: !v.empresa_id ? 'Selecciona una empresa' : null,
      nombre: !v.nombre.trim() ? 'Escribe el nombre del contacto' : null,
    }),
  });

  return (
    <Pagina
      titulo="Empresas y contactos"
      descripcion="Directorio comercial de cuentas y personas de contacto."
      acciones={
        <div className="grupo-botones">
          <button type="button" className="btn btn-primario" onClick={() => setCreandoEmpresa(true)}>Nueva empresa</button>
          <button type="button" className="btn btn-secundario" onClick={() => setCreandoContacto(true)}>Nuevo contacto</button>
        </div>
      }
    >
      <Seccion titulo="Empresas">
        <TablaRecurso
          recurso={empresas}
          etiqueta="Lista de empresas"
          placeholderBusqueda="Buscar por nombre, cédula o sector"
          columnas={[
            { clave: 'nombre', titulo: 'Nombre', ordenable: true },
            { clave: 'identificacion', titulo: 'Cédula' },
            { clave: 'sector', titulo: 'Sector', ordenable: true },
            { clave: 'ciudad', titulo: 'Ciudad' },
            { clave: 'telefono', titulo: 'Teléfono' },
            { clave: 'correo', titulo: 'Correo' },
          ]}
        />
      </Seccion>

      <Seccion titulo="Contactos">
        <TablaRecurso
          recurso={contactos}
          etiqueta="Lista de contactos"
          placeholderBusqueda="Buscar por nombre o empresa"
          columnas={[
            { clave: 'nombre', titulo: 'Nombre', ordenable: true },
            { clave: 'empresa', titulo: 'Empresa' },
            { clave: 'puesto', titulo: 'Puesto' },
            { clave: 'correo', titulo: 'Correo' },
            { clave: 'telefono', titulo: 'Teléfono' },
          ]}
        />
      </Seccion>

      <Dialogo abierto={creandoEmpresa} titulo="Nueva empresa" onCerrar={() => setCreandoEmpresa(false)}>
        {creandoEmpresa && (
          <form className="formulario" noValidate onSubmit={fEmpresa.enviar(async (v) => { await empresas.crear(v); setCreandoEmpresa(false); })}>
            <div className="campo">
              <label className="etiqueta" htmlFor="emp-nombre">Nombre<span className="campo-requerido" aria-hidden="true">*</span></label>
              <input id="emp-nombre" className="input" value={fEmpresa.valores.nombre} onChange={fEmpresa.cambiar('nombre')} required />
              {fEmpresa.errores.nombre && <span className="mensaje-error" role="alert">{fEmpresa.errores.nombre}</span>}
            </div>
            <div className="rejilla rejilla-2">
              <div className="campo">
                <label className="etiqueta" htmlFor="emp-ced">Cédula jurídica</label>
                <input id="emp-ced" className="input" value={fEmpresa.valores.identificacion} onChange={fEmpresa.cambiar('identificacion')} />
              </div>
              <div className="campo">
                <label className="etiqueta" htmlFor="emp-sec">Sector</label>
                <input id="emp-sec" className="input" value={fEmpresa.valores.sector} onChange={fEmpresa.cambiar('sector')} />
              </div>
            </div>
            <div className="rejilla rejilla-2">
              <div className="campo">
                <label className="etiqueta" htmlFor="emp-tel">Teléfono</label>
                <input id="emp-tel" className="input" value={fEmpresa.valores.telefono} onChange={fEmpresa.cambiar('telefono')} />
              </div>
              <div className="campo">
                <label className="etiqueta" htmlFor="emp-correo">Correo</label>
                <input id="emp-correo" type="email" className="input" value={fEmpresa.valores.correo} onChange={fEmpresa.cambiar('correo')} />
              </div>
            </div>
            <div className="tarjeta-pie">
              <button type="button" className="btn btn-secundario" onClick={() => setCreandoEmpresa(false)}>Cancelar</button>
              <button type="submit" className="btn btn-primario" disabled={fEmpresa.enviando}>Guardar empresa</button>
            </div>
          </form>
        )}
      </Dialogo>

      <Dialogo abierto={creandoContacto} titulo="Nuevo contacto" onCerrar={() => setCreandoContacto(false)}>
        {creandoContacto && (
          <form className="formulario" noValidate onSubmit={fContacto.enviar(async (v) => { await contactos.crear({ ...v, empresa_id: Number(v.empresa_id) }); setCreandoContacto(false); })}>
            <CampoSelect
              label="Empresa"
              id="con-empresa"
              required
              placeholder="Selecciona la empresa"
              opciones={empresas.datos.map((e) => ({ value: String(e.id), label: e.nombre }))}
              value={fContacto.valores.empresa_id}
              onChange={fContacto.cambiar('empresa_id')}
              error={fContacto.errores.empresa_id}
            />
            <div className="campo">
              <label className="etiqueta" htmlFor="con-nombre">Nombre del contacto<span className="campo-requerido" aria-hidden="true">*</span></label>
              <input id="con-nombre" className="input" value={fContacto.valores.nombre} onChange={fContacto.cambiar('nombre')} required />
              {fContacto.errores.nombre && <span className="mensaje-error" role="alert">{fContacto.errores.nombre}</span>}
            </div>
            <div className="rejilla rejilla-2">
              <div className="campo">
                <label className="etiqueta" htmlFor="con-puesto">Puesto</label>
                <input id="con-puesto" className="input" value={fContacto.valores.puesto} onChange={fContacto.cambiar('puesto')} />
              </div>
              <div className="campo">
                <label className="etiqueta" htmlFor="con-tel">Teléfono</label>
                <input id="con-tel" className="input" value={fContacto.valores.telefono} onChange={fContacto.cambiar('telefono')} />
              </div>
            </div>
            <div className="campo">
              <label className="etiqueta" htmlFor="con-correo">Correo electrónico</label>
              <input id="con-correo" type="email" className="input" value={fContacto.valores.correo} onChange={fContacto.cambiar('correo')} />
            </div>
            <div className="tarjeta-pie">
              <button type="button" className="btn btn-secundario" onClick={() => setCreandoContacto(false)}>Cancelar</button>
              <button type="submit" className="btn btn-primario" disabled={fContacto.enviando}>Guardar contacto</button>
            </div>
          </form>
        )}
      </Dialogo>
    </Pagina>
  );
}

// Tarjeta para Inicio: muestra alertas de tareas vencidas y oportunidades inactivas
export function InicioCrm() {
  const alertas = useDatos('/api/crm-alertas', 0) || [];
  return (
    <Seccion titulo="Requiere atención" subtitulo="Gestión comercial · tareas y seguimiento">
      <ListaPendientes items={alertas} vacio="No hay alertas comerciales ni tareas vencidas." />
    </Seccion>
  );
}

export default {
  id: 'crm',
  rutas: [
    { path: '/crm', element: <PaginaCrm /> },
    { path: '/crm/empresas', element: <PaginaEmpresas /> },
  ],
  navegacion: {
    grupo: 'Comercial',
    enlaces: [
      { to: '/crm', etiqueta: 'Oportunidades', icono: 'intercambio' },
      { to: '/crm/empresas', etiqueta: 'Empresas y contactos', icono: 'usuarios' },
    ],
  },
  inicio: InicioCrm,
};

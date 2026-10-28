import React, { useCallback, useEffect, useState } from 'react';
import { Link, useParams, useSearchParams } from 'react-router-dom';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { ListaPendientes } from '../../components/layout/ListaPendientes.jsx';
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
import { APP } from '../../app/navegacion.js';
import './imprimir.css';

// Módulo facturación (catálogo de Castor): emisión de facturas con consecutivo,
// líneas con IVA 13 %, pagos parciales y cuentas por cobrar (idea 4 del PDF).
const facturasApi = recursoApi('/api/facturas');
const clientesApi = recursoApi('/api/clientes-fact');
const flujo = flujoApi('/api/facturas');

const ESTADOS = [
  { value: 'borrador', label: 'Borrador' },
  { value: 'emitida', label: 'Emitida' },
  { value: 'pagada', label: 'Pagada' },
  { value: 'anulada', label: 'Anulada' },
];

const METODOS_PAGO = [
  { value: 'sinpe_movil', label: 'SINPE Móvil' },
  { value: 'transferencia', label: 'Transferencia bancaria' },
  { value: 'efectivo', label: 'Efectivo' },
];

const CLASE_ESTADO = {
  borrador: 'insignia-neutra',
  emitida: 'insignia-info',
  pagada: 'insignia-exito',
  anulada: 'insignia-error',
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
    } else {
      setDatos(null);
    }
    return () => { vigente = false; };
  }, [ruta, dependencia]);
  return datos;
}

function NuevaFactura({ onGuardar, onCancelar }) {
  const clientes = useDatos('/api/clientes-fact?todos=1', 0) || { datos: [] };
  const servicios = useDatos('/api/servicios?todos=1', 0) || { datos: [] };

  const hoy = new Date().toISOString().slice(0, 10);
  const en30Dias = new Date(Date.now() + 30 * 86400000).toISOString().slice(0, 10);

  const [clienteId, setClienteId] = useState('');
  const [fechaEmision, setFechaEmision] = useState(hoy);
  const [fechaVencimiento, setFechaVencimiento] = useState(en30Dias);
  const [notas, setNotas] = useState('');
  const [lineas, setLineas] = useState([
    { servicio_id: '', descripcion: '', cantidad: 1, precio_unitario: 0, aplica_iva: true },
  ]);
  const [errorValidacion, setErrorValidacion] = useState(null);

  function agregarLinea() {
    setLineas((prev) => [
      ...prev,
      { servicio_id: '', descripcion: '', cantidad: 1, precio_unitario: 0, aplica_iva: true },
    ]);
  }

  function quitarLinea(index) {
    if (lineas.length === 1) return;
    setLineas((prev) => prev.filter((_, i) => i !== index));
  }

  function actualizarLinea(index, campo, valor) {
    setLineas((prev) => {
      const copia = [...prev];
      const actual = { ...copia[index], [campo]: valor };

      // Si seleccionó un servicio predefinido, llenar automáticamente descripción, precio e IVA
      if (campo === 'servicio_id' && valor) {
        const srv = servicios.datos.find((s) => String(s.id) === String(valor));
        if (srv) {
          actual.descripcion = srv.nombre;
          actual.precio_unitario = srv.precio_unitario;
          actual.aplica_iva = Boolean(srv.aplica_iva);
        }
      }
      copia[index] = actual;
      return copia;
    });
  }

  // Cálculos en vivo para la vista
  const resumenTotales = React.useMemo(() => {
    let sub = 0;
    let imp = 0;
    for (const l of lineas) {
      const cant = Number(l.cantidad) || 0;
      const prec = Number(l.precio_unitario) || 0;
      const lineaSub = cant * prec;
      const lineaImp = l.aplica_iva ? lineaSub * 0.13 : 0;
      sub += lineaSub;
      imp += lineaImp;
    }
    return {
      subtotal: sub,
      impuesto: imp,
      total: sub + imp,
    };
  }, [lineas]);

  async function enviar(e) {
    e.preventDefault();
    if (!clienteId) {
      setErrorValidacion('Selecciona un cliente para la factura');
      return;
    }
    for (const l of lineas) {
      if (!l.descripcion.trim()) {
        setErrorValidacion('Todas las líneas deben tener una descripción');
        return;
      }
      if (Number(l.cantidad) <= 0 || Number(l.precio_unitario) < 0) {
        setErrorValidacion('Revisa las cantidades y precios de las líneas');
        return;
      }
    }
    setErrorValidacion(null);
    await onGuardar({
      cliente_id: Number(clienteId),
      fecha_emision: fechaEmision,
      fecha_vencimiento: fechaVencimiento,
      notas: notas.trim() || null,
      lineas: lineas.map((l) => ({
        servicio_id: l.servicio_id ? Number(l.servicio_id) : null,
        descripcion: l.descripcion.trim(),
        cantidad: Number(l.cantidad),
        precio_unitario: Number(l.precio_unitario),
        aplica_iva: Boolean(l.aplica_iva),
      })),
    });
  }

  return (
    <form className="formulario" onSubmit={enviar}>
      {errorValidacion && <div className="mensaje-error" role="alert">{errorValidacion}</div>}

      <div className="rejilla rejilla-2">
        <CampoSelect
          label="Cliente"
          id="fac-cliente"
          required
          placeholder="Selecciona el cliente"
          opciones={clientes.datos.map((c) => ({ value: String(c.id), label: `${c.nombre} (${c.identificacion})` }))}
          value={clienteId}
          onChange={(e) => setClienteId(e.target.value)}
        />
        <div className="campo">
          <label className="etiqueta" htmlFor="fac-emision">Fecha de emisión<span className="campo-requerido" aria-hidden="true">*</span></label>
          <input
            id="fac-emision"
            type="date"
            className="input"
            value={fechaEmision}
            onChange={(e) => setFechaEmision(e.target.value)}
            required
          />
        </div>
      </div>

      <div className="rejilla rejilla-2">
        <div className="campo">
          <label className="etiqueta" htmlFor="fac-vence">Fecha de vencimiento<span className="campo-requerido" aria-hidden="true">*</span></label>
          <input
            id="fac-vence"
            type="date"
            className="input"
            value={fechaVencimiento}
            onChange={(e) => setFechaVencimiento(e.target.value)}
            required
          />
        </div>
        <div className="campo">
          <label className="etiqueta" htmlFor="fac-notas">Notas o condiciones</label>
          <input
            id="fac-notas"
            className="input"
            placeholder="Ej. Pago a 30 días"
            value={notas}
            onChange={(e) => setNotas(e.target.value)}
          />
        </div>
      </div>

      <h3 className="tarjeta-titulo">Líneas de la factura</h3>
      <div className="tabla-contenedor">
        <table className="tabla" aria-label="Líneas de la nueva factura">
          <thead>
            <tr>
              <th>Servicio (opcional)</th>
              <th>Descripción</th>
              <th className="num">Cantidad</th>
              <th className="num">Precio unitario</th>
              <th>IVA (13 %)</th>
              <th className="num">Total</th>
              <th>Acción</th>
            </tr>
          </thead>
          <tbody>
            {lineas.map((linea, idx) => {
              const subL = (Number(linea.cantidad) || 0) * (Number(linea.precio_unitario) || 0);
              const impL = linea.aplica_iva ? subL * 0.13 : 0;
              const totL = subL + impL;
              return (
                <tr key={idx}>
                  <td>
                    <select
                      className="select"
                      aria-label={`Servicio fila ${idx + 1}`}
                      value={linea.servicio_id}
                      onChange={(e) => actualizarLinea(idx, 'servicio_id', e.target.value)}
                    >
                      <option value="">Personalizado</option>
                      {servicios.datos.map((s) => (
                        <option key={s.id} value={String(s.id)}>{s.nombre}</option>
                      ))}
                    </select>
                  </td>
                  <td>
                    <input
                      className="input"
                      aria-label={`Descripción fila ${idx + 1}`}
                      placeholder="Descripción del ítem"
                      value={linea.descripcion}
                      onChange={(e) => actualizarLinea(idx, 'descripcion', e.target.value)}
                      required
                    />
                  </td>
                  <td>
                    <input
                      type="number"
                      min="1"
                      className="input num"
                      aria-label={`Cantidad fila ${idx + 1}`}
                      value={linea.cantidad}
                      onChange={(e) => actualizarLinea(idx, 'cantidad', e.target.value)}
                      required
                    />
                  </td>
                  <td>
                    <input
                      type="number"
                      min="0"
                      className="input num"
                      aria-label={`Precio unitario fila ${idx + 1}`}
                      value={linea.precio_unitario}
                      onChange={(e) => actualizarLinea(idx, 'precio_unitario', e.target.value)}
                      required
                    />
                  </td>
                  <td>
                    <label className="etiqueta-checkbox">
                      <input
                        type="checkbox"
                        checked={linea.aplica_iva}
                        onChange={(e) => actualizarLinea(idx, 'aplica_iva', e.target.checked)}
                      />
                      13%
                    </label>
                  </td>
                  <td className="num">{formatearMoneda(totL)}</td>
                  <td>
                    <button
                      type="button"
                      className="btn btn-sm btn-fantasma"
                      disabled={lineas.length === 1}
                      onClick={() => quitarLinea(idx)}
                      aria-label={`Quitar línea ${idx + 1}`}
                    >
                      Quitar
                    </button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>

      <div className="grupo-botones">
        <button type="button" className="btn btn-sm btn-secundario" onClick={agregarLinea}>
          + Agregar línea
        </button>
      </div>

      <div className="factura-totales-bloque">
        <div className="factura-totales-tabla">
          <div className="factura-totales-fila">
            <span>Subtotal</span>
            <strong>{formatearMoneda(resumenTotales.subtotal)}</strong>
          </div>
          <div className="factura-totales-fila">
            <span>IVA (13 %)</span>
            <strong>{formatearMoneda(resumenTotales.impuesto)}</strong>
          </div>
          <div className="factura-totales-fila factura-totales-destacado">
            <span>Total</span>
            <strong>{formatearMoneda(resumenTotales.total)}</strong>
          </div>
        </div>
      </div>

      <div className="tarjeta-pie">
        <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>
        <button type="submit" className="btn btn-primario">Crear factura</button>
      </div>
    </form>
  );
}

function DetalleFactura({ factura, onCambio }) {
  const avisos = useAvisos();
  const confirmar = useConfirmar();
  const { tieneRol } = useSesion();

  const [version, setVersion] = useState(0);
  const [pagando, setPagando] = useState(false);
  const [montoPago, setMontoPago] = useState(String(factura.saldo));
  const [metodoPago, setMetodoPago] = useState('sinpe_movil');
  const [refPago, setRefPago] = useState('');

  const lineas = useDatos(`/api/facturas/${factura.id}/lineas`, version) || [];
  const pagos = useDatos(`/api/facturas/${factura.id}/pagos`, version) || [];
  const historial = useDatos(`/api/facturas/${factura.id}/historial`, version) || [];

  async function emitir() {
    try {
      await flujo.cambiarEstado(factura.id, 'emitida');
      avisos.exito(`Factura ${factura.numero} emitida exitosamente`);
      onCambio();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  async function anular() {
    if (await confirmar({
      titulo: `¿Anular factura ${factura.numero}?`,
      mensaje: 'Esta acción cancelará la factura fiscalmente y no se podrá revertir.',
      peligro: true,
    })) {
      try {
        await flujo.cambiarEstado(factura.id, 'anulada');
        avisos.exito(`Factura ${factura.numero} anulada`);
        onCambio();
      } catch (err) {
        avisos.error(err.message);
      }
    }
  }

  async function registrarPago(e) {
    e.preventDefault();
    const monto = Number(montoPago);
    if (!monto || monto <= 0) {
      avisos.error('Escribe un monto válido para el pago');
      return;
    }
    try {
      await api.post(`/api/facturas/${factura.id}/pagos`, {
        monto,
        metodo: metodoPago,
        referencia: refPago.trim() || null,
      });
      avisos.exito('Pago registrado correctamente');
      setPagando(false);
      setVersion((v) => v + 1);
      onCambio();
    } catch (err) {
      avisos.error(err.message);
    }
  }

  return (
    <div className="formulario">
      <div className="factura-imprimir-cabecera">
        <div>
          <span className="ayuda">Cliente</span>
          <h3 className="tarjeta-titulo">{factura.cliente}</h3>
          <span className="ayuda">{factura.cliente_cedula}</span>
        </div>
        <div className="tarjeta-acciones">
          <span className={`insignia ${CLASE_ESTADO[factura.estado] || 'insignia-info'}`}>{titulo(factura.estado)}</span>
          {Boolean(factura.vencida) && <span className="insignia insignia-error">Vencida</span>}
        </div>
      </div>

      <div className="rejilla rejilla-2">
        <div className="item-dato">
          <span className="item-dato-etiqueta">Fecha de emisión</span>
          <strong className="item-dato-valor">{factura.fecha_emision}</strong>
        </div>
        <div className="item-dato">
          <span className="item-dato-etiqueta">Fecha de vencimiento</span>
          <strong className={`item-dato-valor ${factura.vencida ? 'texto-error' : ''}`}>{factura.fecha_vencimiento}</strong>
        </div>
      </div>

      <h3 className="tarjeta-titulo">Detalle de líneas</h3>
      <div className="tabla-contenedor">
        <table className="tabla" aria-label="Líneas de la factura">
          <thead>
            <tr>
              <th>Descripción</th>
              <th className="num">Cantidad</th>
              <th className="num">Precio</th>
              <th>IVA</th>
              <th className="num">Total</th>
            </tr>
          </thead>
          <tbody>
            {lineas.map((l) => (
              <tr key={l.id}>
                <td>{l.descripcion}</td>
                <td className="num">{l.cantidad}</td>
                <td className="num">{formatearMoneda(l.precio_unitario)}</td>
                <td>{l.aplica_iva ? '13%' : '0%'}</td>
                <td className="num">{formatearMoneda(l.total)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="factura-totales-bloque">
        <div className="factura-totales-tabla">
          <div className="factura-totales-fila">
            <span>Subtotal</span>
            <span>{formatearMoneda(factura.subtotal)}</span>
          </div>
          <div className="factura-totales-fila">
            <span>Impuesto IVA</span>
            <span>{formatearMoneda(factura.impuesto)}</span>
          </div>
          <div className="factura-totales-fila factura-totales-destacado">
            <span>Total</span>
            <strong>{formatearMoneda(factura.total)}</strong>
          </div>
          <div className="factura-totales-fila factura-totales-destacado">
            <span>Saldo pendiente</span>
            <strong className={factura.saldo > 0 ? 'factura-saldo-pendiente' : ''}>{formatearMoneda(factura.saldo)}</strong>
          </div>
        </div>
      </div>

      <div className="grupo-botones" role="group" aria-label="Acciones de factura">
        {factura.estado === 'borrador' && (
          <button type="button" className="btn btn-primario btn-sm" onClick={emitir}>
            Emitir factura
          </button>
        )}
        {factura.estado === 'emitida' && factura.saldo > 0 && (
          <button type="button" className="btn btn-primario btn-sm" onClick={() => { setMontoPago(String(factura.saldo)); setPagando(true); }}>
            Registrar pago
          </button>
        )}
        {factura.estado === 'emitida' && factura.saldo === factura.total && tieneRol('admin') && (
          <button type="button" className="btn btn-peligro btn-sm" onClick={anular}>
            Anular factura
          </button>
        )}
        <Link to={`/facturas/${factura.id}/imprimir`} className="btn btn-secundario btn-sm">
          Vista para imprimir
        </Link>
      </div>

      {pagando && (
        <form className="formulario" onSubmit={registrarPago}>
          <h4 className="tarjeta-titulo">Registrar nuevo pago</h4>
          <div className="rejilla rejilla-2">
            <div className="campo">
              <label className="etiqueta" htmlFor="pago-monto">Monto (colones)<span className="campo-requerido" aria-hidden="true">*</span></label>
              <input
                id="pago-monto"
                type="number"
                min="1"
                max={factura.saldo}
                className="input"
                value={montoPago}
                onChange={(e) => setMontoPago(e.target.value)}
                required
              />
            </div>
            <CampoSelect
              label="Método de pago"
              id="pago-metodo"
              required
              opciones={METODOS_PAGO}
              value={metodoPago}
              onChange={(e) => setMetodoPago(e.target.value)}
            />
          </div>
          <div className="campo">
            <label className="etiqueta" htmlFor="pago-ref">Referencia o comprobante</label>
            <input
              id="pago-ref"
              className="input"
              placeholder="Ej. SINPE-123456"
              value={refPago}
              onChange={(e) => setRefPago(e.target.value)}
            />
          </div>
          <div className="grupo-botones">
            <button type="submit" className="btn btn-primario btn-sm">Confirmar pago</button>
            <button type="button" className="btn btn-secundario btn-sm" onClick={() => setPagando(false)}>Cancelar</button>
          </div>
        </form>
      )}

      {pagos.length > 0 && (
        <div>
          <h4 className="tarjeta-titulo">Historial de pagos</h4>
          <ul className="lista-datos">
            {pagos.map((p) => (
              <li key={p.id} className="item-dato">
                <span>{p.fecha} · {formatearMoneda(p.monto)} por {titulo(p.metodo)} {p.referencia ? `(${p.referencia})` : ''}</span>
                <span className="ayuda">{p.usuario || 'Sistema'}</span>
              </li>
            ))}
          </ul>
        </div>
      )}

      <h4 className="tarjeta-titulo">Bitácora de la factura</h4>
      <Historial items={historial} />
    </div>
  );
}

export function PaginaFacturacion() {
  const [params, setParams] = useSearchParams();
  const [creando, setCreando] = useState(false);
  const [version, setVersion] = useState(0);

  const facturas = useRecurso(facturasApi, { nombre: 'Factura', porPagina: 15 });
  const resumen = useDatos('/api/facturacion-resumen', version) || {};
  const alertas = useDatos('/api/facturacion-alertas', version) || [];
  const idSeleccionado = params.get('id');
  const facturaSeleccionada = useDatos(idSeleccionado ? `/api/facturas/${idSeleccionado}` : null, version);

  const { recargar: recargarRecurso } = facturas;
  const recargar = useCallback(() => {
    recargarRecurso();
    setVersion((v) => v + 1);
  }, [recargarRecurso]);

  return (
    <Pagina
      titulo="Facturación y cuentas por cobrar"
      descripcion="Emisión de comprobantes, control de pagos y gestión de cuentas por cobrar."
      acciones={<button type="button" className="btn btn-primario" onClick={() => setCreando(true)}>Nueva factura</button>}
    >
      <Metricas metricas={[
        { etiqueta: 'Total por cobrar', valor: formatearMoneda(resumen.por_cobrar || 0), icono: 'dinero', tono: 'acento' },
        { etiqueta: 'Saldo vencido', valor: formatearMoneda(resumen.vencido || 0), icono: 'alerta', tono: (resumen.vencido || 0) > 0 ? 'error' : 'neutro' },
        { etiqueta: 'Cobrado del mes', valor: formatearMoneda(resumen.cobrado_mes || 0), icono: 'check', tono: 'exito' },
        { etiqueta: 'Facturas emitidas', valor: String(resumen.facturas_emitidas || 0), icono: 'documento', tono: 'info' },
      ]} />

      <Seccion titulo="Requiere atención" subtitulo="Facturas emitidas con fecha de vencimiento superada">
        <ListaPendientes items={alertas} vacio="No hay facturas vencidas pendientes de cobro." />
      </Seccion>

      <Seccion titulo="Registro de facturas">
        <TablaRecurso
          recurso={facturas}
          etiqueta="Lista de facturas"
          placeholderBusqueda="Buscar por número o cliente"
          filtrosExtra={
            <CampoSelect
              label="Estado"
              className="tabla-recurso-filtro"
              placeholder="Todos los estados"
              opciones={ESTADOS}
              value={facturas.filtros.estado || ''}
              onChange={(e) => facturas.filtrar('estado', e.target.value)}
            />
          }
          columnas={[
            { clave: 'numero', titulo: 'Número', ordenable: true },
            { clave: 'cliente', titulo: 'Cliente' },
            { clave: 'fecha_emision', titulo: 'Emisión', ordenable: true },
            { clave: 'fecha_vencimiento', titulo: 'Vencimiento', ordenable: true },
            { clave: 'total', titulo: 'Total', ordenable: true, render: (f) => formatearMoneda(f.total) },
            { clave: 'saldo', titulo: 'Saldo', ordenable: true, render: (f) => (
              <span className={f.saldo > 0 && f.vencida ? 'texto-error' : ''}>{formatearMoneda(f.saldo)}</span>
            ) },
            {
              clave: 'estado',
              titulo: 'Estado',
              render: (f) => (
                <div className="grupo-insignias">
                  <span className={`insignia ${CLASE_ESTADO[f.estado] || 'insignia-info'}`}>{titulo(f.estado)}</span>
                  {Boolean(f.vencida) && <span className="insignia insignia-error">Vencida</span>}
                </div>
              ),
            },
          ]}
          acciones={(f) => (
            <button
              type="button"
              className="btn btn-sm btn-secundario"
              aria-label={`Ver factura ${f.numero}`}
              onClick={() => setParams({ id: String(f.id) })}
            >
              Ver
            </button>
          )}
        />
      </Seccion>

      <Dialogo abierto={creando} ancho="amplio" titulo="Nueva factura" onCerrar={() => setCreando(false)}>
        {creando && (
          <NuevaFactura
            onCancelar={() => setCreando(false)}
            onGuardar={async (valores) => {
              await api.post('/api/facturas', valores);
              setCreando(false);
              recargar();
            }}
          />
        )}
      </Dialogo>

      <Dialogo
        abierto={Boolean(facturaSeleccionada)}
        ancho="amplio"
        titulo={facturaSeleccionada ? `Factura ${facturaSeleccionada.numero}` : ''}
        descripcion={facturaSeleccionada?.cliente}
        onCerrar={() => setParams({})}
      >
        {facturaSeleccionada && <DetalleFactura factura={facturaSeleccionada} onCambio={recargar} />}
      </Dialogo>
    </Pagina>
  );
}

export function PaginaImprimirFactura() {
  const { id } = useParams();
  const factura = useDatos(`/api/facturas/${id}`, id);
  const lineas = useDatos(`/api/facturas/${id}/lineas`, id) || [];
  const pagos = useDatos(`/api/facturas/${id}/pagos`, id) || [];

  if (!factura) {
    return (
      <div className="pagina">
        <p className="ayuda">Cargando comprobante...</p>
      </div>
    );
  }

  return (
    <div className="factura-imprimir">
      <div className="factura-imprimir-cabecera">
        <div>
          <span className="factura-emisor-nombre">{APP.nombre}</span>
          <p className="ayuda">{APP.descripcion || 'Servicios Profesionales Costa Rica'}</p>
        </div>
        <div>
          <div className="factura-imprimir-numero">{factura.numero}</div>
          <span className={`insignia ${CLASE_ESTADO[factura.estado]}`}>{titulo(factura.estado)}</span>
        </div>
      </div>

      <div className="factura-imprimir-meta">
        <div>
          <span className="item-dato-etiqueta">Facturado a:</span>
          <strong>{factura.cliente}</strong>
          <div>Cédula: {factura.cliente_cedula}</div>
          {factura.cliente_correo && <div>Correo: {factura.cliente_correo}</div>}
          {factura.cliente_telefono && <div>Teléfono: {factura.cliente_telefono}</div>}
          {factura.cliente_direccion && <div>Dirección: {factura.cliente_direccion}</div>}
        </div>
        <div>
          <div><strong>Fecha de emisión:</strong> {factura.fecha_emision}</div>
          <div><strong>Fecha de vencimiento:</strong> {factura.fecha_vencimiento}</div>
          {factura.notas && <div><strong>Condiciones:</strong> {factura.notas}</div>}
        </div>
      </div>

      <div className="tabla-contenedor">
        <table className="tabla" aria-label="Detalle de la factura para imprimir">
          <thead>
            <tr>
              <th>Descripción</th>
              <th className="num">Cantidad</th>
              <th className="num">Precio unitario</th>
              <th>IVA</th>
              <th className="num">Total</th>
            </tr>
          </thead>
          <tbody>
            {lineas.map((l) => (
              <tr key={l.id}>
                <td>{l.descripcion}</td>
                <td className="num">{l.cantidad}</td>
                <td className="num">{formatearMoneda(l.precio_unitario)}</td>
                <td>{l.aplica_iva ? '13%' : '0%'}</td>
                <td className="num">{formatearMoneda(l.total)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="factura-totales-bloque">
        <div className="factura-totales-tabla">
          <div className="factura-totales-fila">
            <span>Subtotal</span>
            <span>{formatearMoneda(factura.subtotal)}</span>
          </div>
          <div className="factura-totales-fila">
            <span>IVA (13 %)</span>
            <span>{formatearMoneda(factura.impuesto)}</span>
          </div>
          <div className="factura-totales-fila factura-totales-destacado">
            <span>Total factura</span>
            <strong>{formatearMoneda(factura.total)}</strong>
          </div>
          <div className="factura-totales-fila factura-totales-destacado">
            <span>Saldo a pagar</span>
            <strong className={factura.saldo > 0 ? 'factura-saldo-pendiente' : ''}>{formatearMoneda(factura.saldo)}</strong>
          </div>
        </div>
      </div>

      {pagos.length > 0 && (
        <div className="factura-pagos-bloque">
          <h4 className="tarjeta-titulo">Pagos aplicados</h4>
          <ul className="lista-datos">
            {pagos.map((p) => (
              <li key={p.id} className="item-dato">
                <span>{p.fecha} · {formatearMoneda(p.monto)} ({titulo(p.metodo)})</span>
                <span className="ayuda">{p.referencia || 'Sin referencia'}</span>
              </li>
            ))}
          </ul>
        </div>
      )}

      <div className="tarjeta-pie imprimir-ocultar">
        <Link to="/facturas" className="btn btn-secundario">Volver a facturación</Link>
        <button type="button" className="btn btn-primario" onClick={() => window.print()}>Imprimir comprobante</button>
      </div>
    </div>
  );
}

// Tarjeta para Inicio: facturas vencidas
export function InicioFacturacion() {
  const alertas = useDatos('/api/facturacion-alertas', 0) || [];
  return (
    <Seccion titulo="Requiere atención" subtitulo="Facturación · cuentas por cobrar vencidas">
      <ListaPendientes items={alertas} vacio="No hay facturas vencidas pendientes de cobro." />
    </Seccion>
  );
}

export default {
  id: 'facturacion',
  rutas: [
    { path: '/facturas', element: <PaginaFacturacion /> },
    { path: '/facturas/:id/imprimir', element: <PaginaImprimirFactura /> },
  ],
  navegacion: {
    grupo: 'Finanzas',
    enlaces: [{ to: '/facturas', etiqueta: 'Facturación', icono: 'dinero' }],
  },
  inicio: InicioFacturacion,
};

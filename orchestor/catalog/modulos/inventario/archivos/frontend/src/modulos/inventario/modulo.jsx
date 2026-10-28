import React, { useEffect, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { ListaPendientes } from '../../components/layout/ListaPendientes.jsx';
import { TablaRecurso } from '../../components/layout/TablaRecurso.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { Historial } from '../../components/layout/Historial.jsx';
import { GraficoBarras } from '../../components/graficos/GraficoBarras.jsx';
import { useAvisos } from '../../components/app/Interaccion.jsx';
import { useRecurso } from '../../hooks/useRecurso.js';
import { useFormulario } from '../../hooks/useFormulario.js';
import { api, recursoApi } from '../../services/api.js';
import { formatearMoneda } from '../../lib/formato.js';

// Módulo inventario (catálogo de Castor): artículos, entradas y salidas, alertas de stock mínimo
// y salidas por día. Backend: backend/src/modulos/inventario/index.js.
const articulosApi = recursoApi('/api/articulos');
const TIPOS = [{ value: 'entrada', label: 'Entrada' }, { value: 'salida', label: 'Salida' }, { value: 'ajuste', label: 'Ajuste (stock contado)' }];

function useDatos(ruta, dependencia) {
  const [datos, setDatos] = useState(null);
  useEffect(() => {
    let vigente = true;
    api.get(ruta).then((d) => { if (vigente) setDatos(d); }).catch(() => { if (vigente) setDatos(null); });
    return () => { vigente = false; };
  }, [ruta, dependencia]);
  return datos;
}

function Campo({ f, id, etiqueta, tipo = 'text', requerido = false }) {
  return (
    <div className="campo">
      <label className="etiqueta" htmlFor={`inv-${id}`}>{etiqueta}{requerido && <span className="campo-requerido" aria-hidden="true">*</span>}</label>
      <input id={`inv-${id}`} type={tipo} className="input" value={f.valores[id]} onChange={f.cambiar(id)} aria-invalid={Boolean(f.errores[id])} aria-describedby={f.errores[id] ? `inv-${id}-error` : undefined} />
      {f.errores[id] && <span id={`inv-${id}-error`} className="mensaje-error" role="alert">{f.errores[id]}</span>}
    </div>
  );
}

function NuevoArticulo({ onGuardar, onCancelar }) {
  const f = useFormulario({
    inicial: { nombre: '', sku: '', categoria: '', costo: '0', stock_minimo: '0' },
    validar: (v) => ({ nombre: !v.nombre.trim() ? 'Escribe el nombre' : null, sku: !v.sku.trim() ? 'Escribe el código' : null }),
  });
  return (
    <form className="formulario" noValidate onSubmit={f.enviar((v) => onGuardar({ ...v, costo: Number(v.costo), stock_minimo: Number(v.stock_minimo) }))}>
      <div className="rejilla rejilla-2"><Campo f={f} id="nombre" etiqueta="Nombre" requerido /><Campo f={f} id="sku" etiqueta="Código (SKU)" requerido /></div>
      <div className="rejilla rejilla-2"><Campo f={f} id="categoria" etiqueta="Categoría" /><Campo f={f} id="costo" etiqueta="Costo (₡)" tipo="number" /></div>
      <Campo f={f} id="stock_minimo" etiqueta="Stock mínimo" tipo="number" />
      <div className="tarjeta-pie">
        <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>
        <button type="submit" className="btn btn-primario" disabled={f.enviando}>Crear artículo</button>
      </div>
    </form>
  );
}

function Movimientos({ articulo, onCambio }) {
  const avisos = useAvisos();
  const [version, setVersion] = useState(0);
  const historial = useDatos(`/api/articulos/${articulo.id}/movimientos`, version) || [];
  const f = useFormulario({ inicial: { tipo: 'entrada', cantidad: '', nota: '' }, validar: (v) => ({ cantidad: v.cantidad === '' ? 'Indica la cantidad' : null }) });
  const registrar = f.enviar(async (v) => {
    await api.post(`/api/articulos/${articulo.id}/movimientos`, { ...v, cantidad: Number(v.cantidad) });
    avisos.exito('Movimiento registrado');
    f.reiniciar({ tipo: v.tipo, cantidad: '', nota: '' });
    setVersion((n) => n + 1);
    onCambio();
  });
  return (
    <div className="formulario">
      <form className="formulario" noValidate onSubmit={registrar}>
        <div className="rejilla rejilla-2">
          <CampoSelect label="Tipo" placeholder={null} opciones={TIPOS} value={f.valores.tipo} onChange={f.cambiar('tipo')} />
          <Campo f={f} id="cantidad" etiqueta={f.valores.tipo === 'ajuste' ? 'Stock contado' : 'Cantidad'} tipo="number" requerido />
        </div>
        <Campo f={f} id="nota" etiqueta="Nota" />
        <div className="tarjeta-pie"><button type="submit" className="btn btn-primario" disabled={f.enviando}>Registrar</button></div>
      </form>
      <h3 className="tarjeta-titulo">Movimientos</h3>
      <Historial items={historial.map((m) => ({ id: m.id, fecha: m.fecha, usuario: m.usuario, detalle: `${TIPOS.find((t) => t.value === m.tipo)?.label.split(' ')[0]} ${m.cantidad} → stock ${m.stock_resultante}${m.nota ? ` · ${m.nota}` : ''}` }))} vacio="Sin movimientos todavía." />
    </div>
  );
}

export function PaginaInventario() {
  const [params, setParams] = useSearchParams();
  const articulos = useRecurso(articulosApi, { nombre: 'Artículo', ordenInicial: 'nombre' });
  const [creando, setCreando] = useState(false);
  const [version, setVersion] = useState(0);
  const resumen = useDatos('/api/inventario-resumen', version) || {};
  const alertas = useDatos('/api/inventario-alertas', version) || [];
  const hasta = new Date().toISOString().slice(0, 10);
  const desde = new Date(Date.now() - 13 * 86400000).toISOString().slice(0, 10);
  const reporte = useDatos(`/api/inventario-reporte?desde=${desde}&hasta=${hasta}&periodo=dia`, version);
  const seleccionado = params.get('id') ? articulos.datos.find((a) => String(a.id) === params.get('id')) : null;
  const recargar = () => { articulos.recargar(); setVersion((v) => v + 1); };

  return (
    <Pagina titulo="Inventario" descripcion="Artículos, existencias y movimientos." acciones={<button type="button" className="btn btn-primario" onClick={() => setCreando(true)}>Nuevo artículo</button>}>
      <Metricas metricas={[
        { etiqueta: 'Artículos', valor: String(resumen.articulos ?? '—'), icono: 'paquete', tono: 'acento' },
        { etiqueta: 'Unidades en stock', valor: String(resumen.unidades ?? '—'), icono: 'lista', tono: 'info' },
        { etiqueta: 'Valor del inventario', valor: resumen.valor != null ? formatearMoneda(resumen.valor) : '—', icono: 'dinero', tono: 'exito' },
        { etiqueta: 'Bajo el mínimo', valor: String(resumen.bajo_minimo ?? '—'), icono: 'alerta', tono: 'error' },
      ]} />
      <Seccion titulo="Requiere atención" subtitulo="Artículos en o bajo su stock mínimo">
        <ListaPendientes items={alertas} vacio="Todos los artículos tienen stock suficiente." />
      </Seccion>
      <Seccion titulo="Artículos">
        <TablaRecurso
          recurso={articulos}
          etiqueta="Artículos"
          placeholderBusqueda="Buscar por nombre, código o categoría"
          columnas={[
            { clave: 'sku', titulo: 'SKU' },
            { clave: 'nombre', titulo: 'Nombre', ordenable: true },
            { clave: 'categoria', titulo: 'Categoría' },
            { clave: 'stock', titulo: 'Stock', ordenable: true, alineacion: 'num', render: (a) => <span className={`insignia ${a.stock === 0 ? 'insignia-error' : a.stock <= a.stock_minimo ? 'insignia-aviso' : 'insignia-exito'}`}>{a.stock}</span> },
            { clave: 'costo', titulo: 'Costo', ordenable: true, alineacion: 'num', render: (a) => formatearMoneda(a.costo) },
          ]}
          acciones={(a) => <button type="button" className="btn btn-sm btn-secundario" aria-label={`Movimientos de ${a.nombre}`} onClick={() => setParams({ id: String(a.id) })}>Movimientos</button>}
        />
      </Seccion>
      {reporte && (
        <Seccion titulo="Salidas de los últimos 14 días" subtitulo={`${reporte.total} unidades`}>
          <GraficoBarras datos={reporte.filas.map((f) => ({ etiqueta: f.periodo.slice(5), valor: f.valor }))} titulo="Unidades que salieron por día" resumen={`Salieron ${reporte.total} unidades entre ${desde} y ${hasta}.`} />
        </Seccion>
      )}
      <Dialogo abierto={creando} titulo="Nuevo artículo" onCerrar={() => setCreando(false)}>
        {creando && <NuevoArticulo onCancelar={() => setCreando(false)} onGuardar={async (v) => { await articulos.crear(v); setCreando(false); setVersion((n) => n + 1); }} />}
      </Dialogo>
      <Dialogo abierto={Boolean(seleccionado)} titulo={seleccionado ? `${seleccionado.nombre} · stock ${seleccionado.stock}` : ''} descripcion={seleccionado?.sku} onCerrar={() => setParams({})}>
        {seleccionado && <Movimientos articulo={seleccionado} onCambio={recargar} />}
      </Dialogo>
    </Pagina>
  );
}

export function InicioInventario() {
  const alertas = useDatos('/api/inventario-alertas', 0) || [];
  return (
    <Seccion titulo="Inventario bajo el mínimo" subtitulo="Artículos para reponer">
      <ListaPendientes items={alertas} vacio="Todo el inventario está sobre el mínimo." />
    </Seccion>
  );
}

export default {
  id: 'inventario',
  rutas: [{ path: '/inventario', element: <PaginaInventario /> }],
  navegacion: { grupo: 'Operación', enlaces: [{ to: '/inventario', etiqueta: 'Inventario', icono: 'paquete' }] },
  inicio: InicioInventario,
};

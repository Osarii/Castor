import React from 'react';
import { Pagina, Seccion, Metricas, NavPatrones } from '../../components/layout';
import { formatearMoneda } from '../../lib/formato.js';

const PEDIDOS_RECIENTES = [
  { codigo: 'PED-1042', cliente: 'Supermercado Los Anonos', monto: 480000, estado: 'En preparación', clase: 'insignia-aviso' },
  { codigo: 'PED-1041', cliente: 'Cafetería El Grano de Oro', monto: 125000, estado: 'Despachado', clase: 'insignia-exito' },
  { codigo: 'PED-1040', cliente: 'Distribuidora Del Valle', monto: 950000, estado: 'Entregado', clase: 'insignia-exito' },
  { codigo: 'PED-1039', cliente: 'Sodas Universitarias', monto: 85000, estado: 'Cancelado', clase: 'insignia-error' },
];

const ALERTAS_INVENTARIO = [
  { producto: 'Salsa Lizano tradicional 700ml', categoria: 'Conservas', stock: 0, minimo: 20, estado: 'Agotado', clase: 'insignia-error' },
  { producto: 'Queso Turrialba 400g', categoria: 'Lácteos', stock: 15, minimo: 30, estado: 'Crítico', clase: 'insignia-aviso' },
  { producto: 'Palmito entero en conserva', categoria: 'Conservas', stock: 18, minimo: 25, estado: 'Stock bajo', clase: 'insignia-aviso' },
  { producto: 'Café Tarrazú 500g', categoria: 'Granos', stock: 45, minimo: 40, estado: 'Adecuado', clase: 'insignia-exito' },
];

export function PatronPanel() {
  const metricasData = [
    { etiqueta: 'Ventas de la semana', icono: 'dinero', valor: formatearMoneda(4850000), detalle: '+14% vs semana anterior' },
    { etiqueta: 'Pedidos activos', icono: 'paquete', valor: '12', detalle: '4 para entrega hoy' },
    { etiqueta: 'Clientes atendidos', icono: 'usuarios', valor: '48', detalle: 'Región Central y Huetar' },
    { etiqueta: 'Cumplimiento de entregas', icono: 'grafico', valor: '98,5%', detalle: 'Meta mínima: 95%' },
  ];

  const accionesCabecera = (
    <div className="grupo-botones">
      <button type="button" className="btn btn-secundario">
        Exportar reporte
      </button>
      <button type="button" className="btn btn-primario">
        Nuevo pedido
      </button>
    </div>
  );

  return (
    <Pagina
      titulo="Panel de operaciones agrícolas"
      descripcion="Patrón de panel ejecutivo: métricas de ventas y tablas cortas de pedidos recientes y alertas de inventario."
      acciones={accionesCabecera}
    >
      <NavPatrones />

      <Metricas metricas={metricasData} />

      <div className="rejilla rejilla-2">
        <Seccion
          id="seccion-pedidos-recientes"
          titulo="Últimos pedidos"
          subtitulo="Solicitudes recientes recibidas para despacho comercial."
          acciones={<span className="insignia insignia-info">Semana en curso</span>}
        >
          <div className="tabla-contenedor">
            <table className="tabla" aria-label="Tabla de pedidos recientes">
              <thead>
                <tr>
                  <th>Código</th>
                  <th>Cliente</th>
                  <th className="num">Monto</th>
                  <th>Estado</th>
                </tr>
              </thead>
              <tbody>
                {PEDIDOS_RECIENTES.map((ped) => (
                  <tr key={ped.codigo}>
                    <td><strong>{ped.codigo}</strong></td>
                    <td>{ped.cliente}</td>
                    <td className="num">{formatearMoneda(ped.monto)}</td>
                    <td><span className={`insignia ${ped.clase}`}>{ped.estado}</span></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Seccion>

        <Seccion
          id="seccion-alertas-inventario"
          titulo="Alertas de inventario"
          subtitulo="Productos que alcanzaron o rebasaron el punto de reorden."
          acciones={<span className="insignia insignia-aviso">Atención requerida</span>}
        >
          <div className="tabla-contenedor">
            <table className="tabla" aria-label="Tabla de alertas de inventario">
              <thead>
                <tr>
                  <th>Producto</th>
                  <th className="num">Stock</th>
                  <th className="num">Mínimo</th>
                  <th>Estado</th>
                </tr>
              </thead>
              <tbody>
                {ALERTAS_INVENTARIO.map((alt) => (
                  <tr key={alt.producto}>
                    <td><strong>{alt.producto}</strong></td>
                    <td className="num">{alt.stock}</td>
                    <td className="num">{alt.minimo}</td>
                    <td><span className={`insignia ${alt.clase}`}>{alt.estado}</span></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Seccion>
      </div>
    </Pagina>
  );
}

export default PatronPanel;

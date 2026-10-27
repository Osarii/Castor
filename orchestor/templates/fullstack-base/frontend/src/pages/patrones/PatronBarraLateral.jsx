import React, { useState } from 'react';
import {
  DisposicionLateral,
  CabeceraPagina,
  Metricas,
  NavPatrones,
} from '../../components/layout';
import { formatearMoneda } from '../../lib/formato.js';

export function PatronBarraLateral() {
  const [seccionActiva, setSeccionActiva] = useState('resumen');

  const metricasTendencia = [
    {
      etiqueta: 'Ingresos del mes',
      valor: formatearMoneda(12450000),
      tendencia: { valor: '+18%', tipo: 'exito', etiqueta: 'vs mes anterior' },
    },
    {
      etiqueta: 'Lotes entregados',
      valor: '142 sacos',
      tendencia: { valor: '+12%', tipo: 'exito', etiqueta: 'en tiempo' },
    },
    {
      etiqueta: 'Rechazos de cata',
      valor: '2 lotes',
      tendencia: { valor: '-4%', tipo: 'error', etiqueta: 'meta < 1%' },
    },
    {
      etiqueta: 'Fincas activas',
      valor: '58 fincas',
      tendencia: { valor: 'Estable', tipo: 'neutro', etiqueta: 'zona Dota' },
    },
  ];

  const barraLateral = (
    <>
      <div>
        <h3 className="tarjeta-titulo layout-lateral-marca">
          Castor Agrícola
        </h3>
        <nav className="layout-lateral-nav" aria-label="Navegación de módulos">
          <button
            type="button"
            className={`layout-lateral-item ${seccionActiva === 'resumen' ? 'activo' : ''}`}
            onClick={() => setSeccionActiva('resumen')}
          >
            Resumen general
          </button>
          <button
            type="button"
            className={`layout-lateral-item ${seccionActiva === 'catalogo' ? 'activo' : ''}`}
            onClick={() => setSeccionActiva('catalogo')}
          >
            Catálogo de cosechas
          </button>
          <button
            type="button"
            className={`layout-lateral-item ${seccionActiva === 'despachos' ? 'activo' : ''}`}
            onClick={() => setSeccionActiva('despachos')}
          >
            Órdenes de despacho
          </button>
          <button
            type="button"
            className={`layout-lateral-item ${seccionActiva === 'productores' ? 'activo' : ''}`}
            onClick={() => setSeccionActiva('productores')}
          >
            Productores asociados
          </button>
        </nav>
      </div>

      <div className="layout-lateral-pie">
        <span className="etiqueta">Operador activo</span>
        <span className="layout-lateral-usuario">
          M. Gamboa (Santa María de Dota)
        </span>
      </div>
    </>
  );

  return (
    <div className="pagina">
      <NavPatrones />

      <DisposicionLateral barraLateral={barraLateral}>
        <CabeceraPagina
          migas={[
            { texto: 'Inicio', to: '/' },
            { texto: 'Patrones', to: '/patrones/listado' },
            { texto: 'Barra lateral' },
            { texto: seccionActiva === 'resumen' ? 'Resumen general' : 'Módulo activo' },
          ]}
          titulo="Centro de control y operaciones agrícolas"
          descripcion="Adaptación del layout vertical de Tabler y sidebar de shadcn/ui: barra de navegación lateral colapsable en móvil, migas de pan y métricas con tendencia."
          acciones={
            <button type="button" className="btn btn-primario">
              Generar reporte
            </button>
          }
        />

        <div className="espaciado-seccion">
          <Metricas metricas={metricasTendencia} />
        </div>

        <div className="tarjeta espaciado-seccion">
          <div className="tarjeta-cabecera">
            <h2 className="tarjeta-titulo">Despachos programados para hoy</h2>
            <span className="insignia insignia-info">Ruta puerto Moín</span>
          </div>
          <div className="tabla-contenedor">
            <table className="tabla" aria-label="Tabla de despachos programados">
              <thead>
                <tr>
                  <th>Código</th>
                  <th>Destino</th>
                  <th>Variedad</th>
                  <th className="num">Sacos</th>
                  <th>Estado</th>
                </tr>
              </thead>
              <tbody>
                <tr>
                  <td><strong>DSP-2026-88</strong></td>
                  <td>Terminal Moín (Limón)</td>
                  <td>Café Geisha Especial</td>
                  <td className="num">40</td>
                  <td><span className="insignia insignia-aviso">En tránsito</span></td>
                </tr>
                <tr>
                  <td><strong>DSP-2026-89</strong></td>
                  <td>Tostadora Los Ángeles</td>
                  <td>Caturra y Catuaí Lavado</td>
                  <td className="num">25</td>
                  <td><span className="insignia insignia-exito">Entregado</span></td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </DisposicionLateral>
    </div>
  );
}

export default PatronBarraLateral;

import React, { useState } from 'react';
import {
  Pagina,
  CabeceraPagina,
  TablaDatos,
  MenuAcciones,
  NavPatrones,
} from '../../components/layout';
import { formatearMoneda } from '../../lib/formato.js';

const DATOS_INVENTARIO = [
  { id: 1, codigo: 'PROD-001', nombre: 'Café Tarrazú Reserva Especial 500g', categoria: 'Granos', precio: 5800, stock: 45, estado: 'Disponible' },
  { id: 2, codigo: 'PROD-002', nombre: 'Piña Golden madura para exportación', categoria: 'Frutas', precio: 1200, stock: 60, estado: 'Disponible' },
  { id: 3, codigo: 'PROD-003', nombre: 'Palmito entero en conserva artesanal', categoria: 'Conservas', precio: 2450, stock: 18, estado: 'Stock bajo' },
  { id: 4, codigo: 'PROD-004', nombre: 'Queso Turrialba tradicional con denominación de origen', categoria: 'Lácteos', precio: 3100, stock: 15, estado: 'Stock bajo' },
  { id: 5, codigo: 'PROD-005', nombre: 'Salsa Lizano receta tradicional botella 700ml', categoria: 'Conservas', precio: 1950, stock: 0, estado: 'Agotado' },
  { id: 6, codigo: 'PROD-006', nombre: 'Miel de abeja pura de bosque tropical 350g', categoria: 'Conservas', precio: 4200, stock: 30, estado: 'Disponible' },
  { id: 7, codigo: 'PROD-007', nombre: 'Guayaba taiwanesa seleccionada en caja', categoria: 'Frutas', precio: 1800, stock: 25, estado: 'Disponible' },
  { id: 8, codigo: 'PROD-008', nombre: 'Café orgánico Dota tostado medio 1kg', categoria: 'Granos', precio: 9500, stock: 12, estado: 'Stock bajo' },
];

export function PatronTablaDatos() {
  const [busqueda, setBusqueda] = useState('');
  const [categoriaFiltro, setCategoriaFiltro] = useState('');
  const [paginaActual, setPaginaActual] = useState(1);
  const [mensajeNotificacion, setMensajeNotificacion] = useState('');
  const filasPorPagina = 4;

  const datosFiltrados = DATOS_INVENTARIO.filter((item) => {
    const coincideTexto =
      item.nombre.toLowerCase().includes(busqueda.toLowerCase()) ||
      item.codigo.toLowerCase().includes(busqueda.toLowerCase());
    const coincideCategoria = categoriaFiltro === '' || item.categoria === categoriaFiltro;
    return coincideTexto && coincideCategoria;
  });

  const totalPaginas = Math.ceil(datosFiltrados.length / filasPorPagina) || 1;
  const inicioIndice = (paginaActual - 1) * filasPorPagina;
  const datosPaginados = datosFiltrados.slice(inicioIndice, inicioIndice + filasPorPagina);

  const columnas = [
    { clave: 'codigo', titulo: 'Código' },
    {
      clave: 'nombre',
      titulo: 'Producto',
      render: (fila) => (
        <span className="celda-truncada" title={fila.nombre}>
          <strong>{fila.nombre}</strong>
        </span>
      ),
    },
    { clave: 'categoria', titulo: 'Categoría' },
    {
      clave: 'precio',
      titulo: 'Precio',
      alineacion: 'num',
      render: (fila) => formatearMoneda(fila.precio),
    },
    { clave: 'stock', titulo: 'Stock', alineacion: 'num' },
    {
      clave: 'estado',
      titulo: 'Estado',
      render: (fila) => {
        const clase =
          fila.estado === 'Agotado'
            ? 'insignia-error'
            : fila.estado === 'Stock bajo'
            ? 'insignia-aviso'
            : 'insignia-exito';
        return <span className={`insignia ${clase}`}>{fila.estado}</span>;
      },
    },
    {
      clave: 'acciones',
      titulo: 'Acciones',
      alineacion: 'derecha',
      render: (fila) => (
        <MenuAcciones
          label={`Acciones para ${fila.nombre}`}
          acciones={[
            {
              etiqueta: 'Ver detalle',
              onClick: () => setMensajeNotificacion(`Consultando ficha de ${fila.codigo}`),
            },
            {
              etiqueta: 'Editar producto',
              onClick: () => setMensajeNotificacion(`Editando ${fila.nombre}`),
            },
            {
              etiqueta: 'Eliminar registro',
              peligro: true,
              onClick: () => setMensajeNotificacion(`Solicitud de baja para ${fila.codigo}`),
            },
          ]}
        />
      ),
    },
  ];

  return (
    <div className="pagina">
      <CabeceraPagina
        migas={[
          { texto: 'Inicio', to: '/' },
          { texto: 'Patrones', to: '/patrones/listado' },
          { texto: 'Tabla de datos' },
        ]}
        titulo="Catálogo comercial de productos agrícolas"
        descripcion="Adaptación del patrón data table de shadcn/ui y Tabler: búsqueda en tiempo real, columnas con truncado accesible, paginación y menú desplegable por fila."
        acciones={
          <button type="button" className="btn btn-primario">
            Nuevo registro
          </button>
        }
      />

      <NavPatrones />

      {mensajeNotificacion && (
        <div className="aviso aviso-info" role="status">
          <span>{mensajeNotificacion}</span>
        </div>
      )}

      <div className="tarjeta">
        <TablaDatos
          columnas={columnas}
          datos={datosPaginados}
          filtroBusqueda={busqueda}
          onBusqueda={(val) => {
            setBusqueda(val);
            setPaginaActual(1);
          }}
          placeholderBusqueda="Buscar por código o producto…"
          filtroSelector={
            <select
              className="select"
              value={categoriaFiltro}
              onChange={(e) => {
                setCategoriaFiltro(e.target.value);
                setPaginaActual(1);
              }}
              aria-label="Filtrar por categoría"
            >
              <option value="">Todas las categorías</option>
              <option value="Granos">Granos</option>
              <option value="Frutas">Frutas</option>
              <option value="Conservas">Conservas</option>
              <option value="Lácteos">Lácteos</option>
            </select>
          }
          paginaActual={paginaActual}
          totalPaginas={totalPaginas}
          onPaginaAnterior={() => setPaginaActual((p) => Math.max(1, p - 1))}
          onPaginaSiguiente={() => setPaginaActual((p) => Math.min(totalPaginas, p + 1))}
          totalRegistros={datosFiltrados.length}
          ariaLabel="Tabla de catálogo de productos agrícolas"
        />
      </div>
    </div>
  );
}

export default PatronTablaDatos;

import React, { useState } from 'react';
import {
  Pagina,
  Seccion,
  RejillaListaFormulario,
  Metricas,
  EstadoDatos,
  CampoSelect,
  NavPatrones,
} from '../../components/layout';
import { formatearMoneda } from '../../lib/formato.js';

const CATEGORIAS_EJEMPLO = [
  { value: 'granos', label: 'Café y granos básicos' },
  { value: 'frutas', label: 'Frutas tropicales' },
  { value: 'lacteos', label: 'Lácteos artesanales' },
  { value: 'conservas', label: 'Conservas y salsas' },
];

const PRODUCTOS_INICIALES = [
  { id: 1, nombre: 'Café Tarrazú 500g', categoria: 'Café y granos básicos', catKey: 'granos', precio: 5800, stock: 45 },
  { id: 2, nombre: 'Piña Golden madura', categoria: 'Frutas tropicales', catKey: 'frutas', precio: 1200, stock: 60 },
  { id: 3, nombre: 'Palmito entero en conserva', categoria: 'Conservas y salsas', catKey: 'conservas', precio: 2450, stock: 18 },
  { id: 4, nombre: 'Queso Turrialba 400g', categoria: 'Lácteos artesanales', catKey: 'lacteos', precio: 3100, stock: 15 },
  { id: 5, nombre: 'Salsa Lizano tradicional 700ml', categoria: 'Conservas y salsas', catKey: 'conservas', precio: 1950, stock: 0 },
];

export function PatronListado() {
  const [productos, setProductos] = useState(PRODUCTOS_INICIALES);
  const [simularEstado, setSimularEstado] = useState('normal'); // 'normal' | 'loading' | 'error' | 'vacio'

  // Estado del formulario
  const [nombre, setNombre] = useState('');
  const [categoria, setCategoria] = useState('');
  const [precio, setPrecio] = useState('');
  const [stock, setStock] = useState('');
  const [errorCategoria, setErrorCategoria] = useState('');

  const precioNum = Number(precio);
  const stockNum = Number(stock);
  const formularioValido =
    nombre.trim().length > 0 &&
    categoria !== '' &&
    !isNaN(precioNum) &&
    precioNum > 0 &&
    !isNaN(stockNum) &&
    stockNum >= 0;

  const handleSubmit = (e) => {
    e.preventDefault();
    if (!formularioValido) return;

    const catObj = CATEGORIAS_EJEMPLO.find((c) => c.value === categoria);
    const nuevo = {
      id: Date.now(),
      nombre: nombre.trim(),
      categoria: catObj ? catObj.label : categoria,
      catKey: categoria,
      precio: precioNum,
      stock: stockNum,
    };

    setProductos([nuevo, ...productos]);
    setNombre('');
    setCategoria('');
    setPrecio('');
    setStock('');
    setErrorCategoria('');
  };

  const handleDescontar = (id) => {
    setProductos((prev) =>
      prev.map((p) => {
        if (p.id === id && p.stock > 0) {
          return { ...p, stock: p.stock - 1 };
        }
        return p;
      })
    );
  };

  const restablecerDatos = () => {
    setProductos(PRODUCTOS_INICIALES);
    setSimularEstado('normal');
  };

  // Cálculo de métricas
  const totalItems = productos.length;
  const valorInventario = productos.reduce((acc, p) => acc + p.precio * p.stock, 0);
  const totalUnidades = productos.reduce((acc, p) => acc + p.stock, 0);
  const totalAgotados = productos.filter((p) => p.stock === 0).length;

  const metricasData = [
    { etiqueta: 'Total productos', icono: 'paquete', valor: String(totalItems), detalle: 'En catálogo activo' },
    { etiqueta: 'Valor en inventario', icono: 'dinero', valor: formatearMoneda(valorInventario), detalle: 'Precio de lista' },
    { etiqueta: 'Unidades en stock', icono: 'lista', valor: String(totalUnidades), detalle: 'Disponibilidad física' },
    { etiqueta: 'Productos agotados', icono: 'alerta', valor: String(totalAgotados), detalle: totalAgotados > 0 ? 'Requiere reposición' : 'Inventario completo' },
  ];

  return (
    <Pagina
      titulo="Catálogo y registro de productos"
      descripcion="Patrón de listado con alta: métricas superiores, formulario en dos columnas y tabla de inventario en colones costarricenses (CRC)."
      acciones={
        <button type="button" className="btn btn-secundario">
          Exportar catálogo
        </button>
      }
    >
      <NavPatrones />

      <Metricas metricas={metricasData} />

      <RejillaListaFormulario
        formulario={
          <Seccion
            id="seccion-alta-producto"
            titulo="Registrar nuevo producto"
            subtitulo="Completa los datos del producto para añadirlo al inventario."
          >
            <form className="formulario" onSubmit={handleSubmit}>
              <div className="campo">
                <label className="etiqueta" htmlFor="campo-nombre-producto">
                  Nombre del producto
                  <span className="campo-requerido" aria-hidden="true">*</span>
                </label>
                <input
                  id="campo-nombre-producto"
                  className="input"
                  type="text"
                  placeholder="Ej. Café Tarrazú 500g"
                  value={nombre}
                  onChange={(e) => setNombre(e.target.value)}
                  required
                />
              </div>

              <CampoSelect
                id="campo-categoria-producto"
                label="Categoría"
                opciones={CATEGORIAS_EJEMPLO}
                value={categoria}
                onChange={(e) => {
                  setCategoria(e.target.value);
                  if (errorCategoria) setErrorCategoria('');
                }}
                error={errorCategoria}
                placeholder="Selecciona una categoría…"
                required
              />

              <div className="campo">
                <label className="etiqueta" htmlFor="campo-precio-producto">
                  Precio unitario (CRC)
                  <span className="campo-requerido" aria-hidden="true">*</span>
                </label>
                <input
                  id="campo-precio-producto"
                  className="input"
                  type="number"
                  min="1"
                  step="50"
                  placeholder="Ej. 2500"
                  value={precio}
                  onChange={(e) => setPrecio(e.target.value)}
                  required
                />
              </div>

              <div className="campo">
                <label className="etiqueta" htmlFor="campo-stock-producto">
                  Stock inicial (unidades)
                  <span className="campo-requerido" aria-hidden="true">*</span>
                </label>
                <input
                  id="campo-stock-producto"
                  className="input"
                  type="number"
                  min="0"
                  step="1"
                  placeholder="Ej. 25"
                  value={stock}
                  onChange={(e) => setStock(e.target.value)}
                  required
                />
              </div>

              <div className="tarjeta-pie tarjeta-pie-formulario">
                <button
                  type="submit"
                  className="btn btn-primario"
                  disabled={!formularioValido}
                  title={!formularioValido ? 'Completa todos los campos obligatorios para registrar el producto' : 'Guardar producto en el catálogo'}
                >
                  Registrar producto
                </button>
              </div>
            </form>
          </Seccion>
        }
        listado={
          <Seccion
            id="seccion-listado-productos"
            titulo="Inventario disponible"
            subtitulo="Artículos registrados con precio en colones y disponibilidad física."
            acciones={
              <span className="insignia insignia-neutra">{productos.length} registros</span>
            }
          >
            <EstadoDatos
              loading={simularEstado === 'loading'}
              error={simularEstado === 'error' ? 'No se pudo sincronizar el inventario con el servicio de bodega.' : null}
              vacio={simularEstado === 'vacio' || productos.length === 0}
              textoCargando="Cargando existencias del inventario…"
              tituloVacio="No hay productos registrados"
              mensajeVacio="El catálogo se encuentra vacío. Registra un nuevo producto con el formulario lateral o restablece los datos de demostración."
              accionVacio={
                <button type="button" className="btn btn-primario" onClick={restablecerDatos}>
                  Cargar datos de ejemplo
                </button>
              }
              onReintentar={restablecerDatos}
            >
              <div className="tabla-contenedor">
                <table className="tabla" aria-label="Tabla de inventario de productos">
                  <thead>
                    <tr>
                      <th>Producto</th>
                      <th>Categoría</th>
                      <th className="num">Precio</th>
                      <th className="num">Stock</th>
                      <th>Estado</th>
                      <th className="texto-derecha">Acciones</th>
                    </tr>
                  </thead>
                  <tbody>
                    {productos.map((prod) => {
                      const estaAgotado = prod.stock <= 0;
                      return (
                        <tr key={prod.id}>
                          <td>
                            <span className="celda-truncada" title={prod.nombre}>
                              <strong>{prod.nombre}</strong>
                            </span>
                          </td>
                          <td>{prod.categoria}</td>
                          <td className="num">{formatearMoneda(prod.precio)}</td>
                          <td className="num">{prod.stock}</td>
                          <td>
                            {estaAgotado ? (
                              <span className="insignia insignia-error">Agotado</span>
                            ) : prod.stock < 20 ? (
                              <span className="insignia insignia-aviso">Stock bajo</span>
                            ) : (
                              <span className="insignia insignia-exito">Disponible</span>
                            )}
                          </td>
                          <td className="texto-derecha">
                            <button
                              type="button"
                              className="btn btn-sm btn-secundario"
                              onClick={() => handleDescontar(prod.id)}
                              disabled={estaAgotado}
                              title={
                                estaAgotado
                                  ? `No se puede descontar: ${prod.nombre} está agotado`
                                  : `Descontar una unidad de ${prod.nombre}`
                              }
                              aria-describedby={estaAgotado ? `motivo-agotado-${prod.id}` : undefined}
                            >
                              Descontar
                            </button>
                            {estaAgotado && (
                              <span id={`motivo-agotado-${prod.id}`} className="sr-only">
                                Producto agotado sin stock disponible
                              </span>
                            )}
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            </EstadoDatos>
          </Seccion>
        }
      />

      <Seccion
        id="seccion-demostracion-estados"
        titulo="Demostración de estados"
        subtitulo="Controles de prueba para simular los estados de carga, error y vacío de EstadoDatos."
      >
        <div className="grupo-botones">
          <button
            type="button"
            className={`btn btn-sm ${simularEstado === 'loading' ? 'btn-primario' : 'btn-secundario'}`}
            onClick={() => setSimularEstado(simularEstado === 'loading' ? 'normal' : 'loading')}
          >
            {simularEstado === 'loading' ? 'Quitar carga' : 'Simular carga'}
          </button>
          <button
            type="button"
            className={`btn btn-sm ${simularEstado === 'error' ? 'btn-primario' : 'btn-secundario'}`}
            onClick={() => setSimularEstado(simularEstado === 'error' ? 'normal' : 'error')}
          >
            {simularEstado === 'error' ? 'Quitar error' : 'Simular error'}
          </button>
          <button
            type="button"
            className={`btn btn-sm ${simularEstado === 'vacio' ? 'btn-primario' : 'btn-secundario'}`}
            onClick={() => setSimularEstado(simularEstado === 'vacio' ? 'normal' : 'vacio')}
          >
            {simularEstado === 'vacio' ? 'Quitar vacío' : 'Simular vacío'}
          </button>
          <button
            type="button"
            className="btn btn-sm btn-secundario"
            onClick={restablecerDatos}
          >
            Restablecer datos
          </button>
        </div>
      </Seccion>
    </Pagina>
  );
}

export default PatronListado;

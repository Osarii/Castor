import React, { useState, useEffect } from 'react';
import { formatearMoneda } from '../lib/formato.js';

export default function Ejemplo() {
  const [tema, setTema] = useState('dark');
  const [cargando, setCargando] = useState(false);
  const [formEnviado, setFormEnviado] = useState(false);
  const [formNombre, setFormNombre] = useState('');
  const [formCategoria, setFormCategoria] = useState('1');
  const [formPrecio, setFormPrecio] = useState('');
  const [formStock, setFormStock] = useState('');
  const [formDesc, setFormDesc] = useState('');

  const [productos, setProductos] = useState([
    { id: 1, nombre: 'Agua mineral 1L', categoria: 'Bebidas', precio: 12.50, stock: 40, estado: 'Disponible', badge: 'insignia-exito' },
    { id: 2, nombre: 'Zumo de naranja', categoria: 'Bebidas', precio: 2.20, stock: 15, estado: 'Disponible', badge: 'insignia-exito' },
    { id: 3, nombre: 'Patatas fritas artesanas', categoria: 'Snacks', precio: 1.80, stock: 5, estado: 'Bajo stock', badge: 'insignia-aviso' },
    { id: 4, nombre: 'Detergente ecológico', categoria: 'Limpieza', precio: 8.95, stock: 0, estado: 'Agotado', badge: 'insignia-error' },
  ]);

  const descontarStock = (id) => {
    setProductos((prev) =>
      prev.map((p) => {
        if (p.id !== id || p.stock <= 0) return p;
        const nuevoStock = p.stock - 1;
        let nuevoEstado = p.estado;
        let nuevoBadge = p.badge;
        if (nuevoStock === 0) {
          nuevoEstado = 'Agotado';
          nuevoBadge = 'insignia-error';
        } else if (nuevoStock < 10) {
          nuevoEstado = 'Bajo stock';
          nuevoBadge = 'insignia-aviso';
        }
        return { ...p, stock: nuevoStock, estado: nuevoEstado, badge: nuevoBadge };
      })
    );
  };

  const nombreError = formEnviado && !formNombre.trim();

  let precioMensajeError = '';
  if (formEnviado) {
    if (!formPrecio.trim()) {
      precioMensajeError = 'El precio es obligatorio.';
    } else if (Number(formPrecio) <= 0) {
      precioMensajeError = 'El precio debe ser mayor a 0.';
    }
  }

  let stockMensajeError = '';
  if (formEnviado) {
    if (!formStock.trim()) {
      stockMensajeError = 'El stock es obligatorio.';
    } else if (Number(formStock) < 0) {
      stockMensajeError = 'El stock no puede ser un valor negativo.';
    }
  }

  useEffect(() => {
    const actual = document.documentElement.getAttribute('data-theme') || 'dark';
    setTema(actual);
  }, []);

  const alternarTema = () => {
    const nuevoTema = tema === 'dark' ? 'light' : 'dark';
    setTema(nuevoTema);
    document.documentElement.setAttribute('data-theme', nuevoTema);
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--espacio-8)' }}>
      {/* Cabecera de la guía de estilo */}
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', flexWrap: 'wrap', gap: 'var(--espacio-4)' }}>
        <div>
          <h1>Sistema de Diseño Castor</h1>
          <p>Componentes reutilizables, tokens CSS, accesibilidad AA y soporte para modo oscuro y claro.</p>
        </div>
        <button type="button" className="btn btn-secundario" onClick={alternarTema} aria-label="Alternar tema">
          {tema === 'dark' ? '☀️ Cambiar a tema claro' : '🌙 Cambiar a tema oscuro'}
        </button>
      </div>

      {/* Sección 1: Botones e Insignias */}
      <section className="tarjeta">
        <div className="tarjeta-cabecera">
          <div>
            <h2 className="tarjeta-titulo">1. Botones e Insignias</h2>
            <p className="tarjeta-subtitulo">Estados hover, active, focus-visible y disabled.</p>
          </div>
        </div>

        <div className="tarjeta-cuerpo">
          <div>
            <h3 style={{ fontSize: 'var(--texto-base)', marginBottom: 'var(--espacio-2)' }}>Variantes de Botón</h3>
            <div className="grupo-botones">
              <button type="button" className="btn btn-primario">Botón primario</button>
              <button type="button" className="btn btn-secundario">Botón secundario</button>
              <button type="button" className="btn btn-peligro">Botón de peligro</button>
              <button type="button" className="btn btn-primario" disabled>Deshabilitado</button>
              <button type="button" className="btn btn-secundario btn-sm">Pequeño (.btn-sm)</button>
              <button type="button" className="btn btn-primario btn-lg">Grande (.btn-lg)</button>
            </div>
          </div>

          <hr className="separador" style={{ margin: 'var(--espacio-3) 0' }} />

          <div>
            <h3 style={{ fontSize: 'var(--texto-base)', marginBottom: 'var(--espacio-2)' }}>Insignias de Estado</h3>
            <div className="grupo-botones">
              <span className="insignia insignia-exito">● En stock</span>
              <span className="insignia insignia-aviso">▲ Stock bajo</span>
              <span className="insignia insignia-error">✕ Agotado</span>
              <span className="insignia insignia-info">ℹ Novedad</span>
              <span className="insignia insignia-neutra">Borrador</span>
            </div>
          </div>
        </div>
      </section>

      {/* Sección 2: Avisos generales y banners */}
      <section className="tarjeta">
        <div className="tarjeta-cabecera">
          <div>
            <h2 className="tarjeta-titulo">2. Avisos y Alertas</h2>
            <p className="tarjeta-subtitulo">Mensajes contextuales y avisos del servidor.</p>
          </div>
        </div>

        <div className="tarjeta-cuerpo">
          <div className="aviso aviso-info">
            <strong>Información:</strong> La sincronización con la base de datos se realiza automáticamente.
          </div>
          <div className="aviso aviso-exito">
            <strong>Éxito:</strong> Producto &quot;Agua mineral 1L&quot; creado correctamente.
          </div>
          <div className="aviso aviso-aviso">
            <strong>Aviso:</strong> El stock actual está por debajo del umbral mínimo de seguridad.
          </div>
          <div className="aviso aviso-error">
            <strong>Error 409:</strong> Categoría no encontrada en el catálogo. Revisa el identificador.
          </div>
        </div>
      </section>

      {/* Sección 3: Formulario */}
      <section className="tarjeta">
        <div className="tarjeta-cabecera">
          <div>
            <h2 className="tarjeta-titulo">3. Formularios y Campos</h2>
            <p className="tarjeta-subtitulo">Etiquetas, inputs, selects, validación y mensajes de error.</p>
          </div>
        </div>

        <form
          className="formulario"
          onSubmit={(e) => {
            e.preventDefault();
            setFormEnviado(true);
          }}
          noValidate
        >
          <div className="rejilla rejilla-2">
            <div className="campo">
              <label className="etiqueta" htmlFor="ej-nombre">Nombre del producto *</label>
              <input
                id="ej-nombre"
                className={nombreError ? "input input-error" : "input"}
                type="text"
                placeholder="Ej. Agua mineral 1L"
                value={formNombre}
                onChange={(e) => setFormNombre(e.target.value)}
                aria-invalid={nombreError ? "true" : undefined}
                aria-describedby={nombreError ? "error-nombre" : undefined}
                required
              />
              {nombreError ? (
                <span id="error-nombre" className="mensaje-error" role="alert">
                  El nombre del producto es obligatorio.
                </span>
              ) : (
                <span className="ayuda">Nombre descriptivo para el catálogo.</span>
              )}
            </div>

            <div className="campo">
              <label className="etiqueta" htmlFor="ej-categoria">Categoría</label>
              <select
                id="ej-categoria"
                className="select"
                value={formCategoria}
                onChange={(e) => setFormCategoria(e.target.value)}
              >
                <option value="1">Bebidas (ID: 1)</option>
                <option value="2">Snacks (ID: 2)</option>
                <option value="3">Limpieza (ID: 3)</option>
              </select>
            </div>
          </div>

          <div className="rejilla rejilla-2">
            <div className="campo">
              <label className="etiqueta" htmlFor="ej-precio">Precio (CRC) *</label>
              <input
                id="ej-precio"
                className={precioMensajeError ? "input input-error" : "input"}
                type="number"
                step="0.01"
                placeholder="0.00"
                value={formPrecio}
                onChange={(e) => setFormPrecio(e.target.value)}
                aria-invalid={precioMensajeError ? "true" : undefined}
                aria-describedby={precioMensajeError ? "error-precio" : undefined}
                required
              />
              {precioMensajeError && (
                <span id="error-precio" className="mensaje-error" role="alert">
                  {precioMensajeError}
                </span>
              )}
            </div>

            <div className="campo">
              <label className="etiqueta" htmlFor="ej-stock">Stock disponible *</label>
              <input
                id="ej-stock"
                className={stockMensajeError ? "input input-error" : "input"}
                type="number"
                placeholder="0"
                value={formStock}
                onChange={(e) => setFormStock(e.target.value)}
                aria-invalid={stockMensajeError ? "true" : undefined}
                aria-describedby={stockMensajeError ? "error-stock" : undefined}
                required
              />
              {stockMensajeError && (
                <span id="error-stock" className="mensaje-error" role="alert">
                  {stockMensajeError}
                </span>
              )}
            </div>
          </div>

          <div className="campo">
            <label className="etiqueta" htmlFor="ej-desc">Descripción adicional</label>
            <textarea
              id="ej-desc"
              className="textarea"
              placeholder="Notas sobre el producto..."
              rows={3}
              value={formDesc}
              onChange={(e) => setFormDesc(e.target.value)}
            />
          </div>

          <div className="tarjeta-pie">
            <button
              type="button"
              className="btn btn-secundario"
              onClick={() => {
                setFormEnviado(false);
                setFormNombre("");
                setFormPrecio("");
                setFormStock("");
                setFormDesc("");
              }}
            >
              Limpiar
            </button>
            <button type="submit" className="btn btn-primario">Guardar producto</button>
          </div>
        </form>
      </section>

      {/* Sección 4: Tabla de datos */}
      <section className="tarjeta" aria-labelledby="titulo-tabla-datos">
        <div className="tarjeta-cabecera">
          <div>
            <h2 id="titulo-tabla-datos" className="tarjeta-titulo">4. Tabla de Datos</h2>
            <p className="tarjeta-subtitulo">Filas alternas, cabecera fija, valores numéricos tabulares alineados a la derecha.</p>
          </div>
          <button type="button" className="btn btn-secundario btn-sm">Exportar CSV</button>
        </div>

        <div className="tabla-contenedor">
          <table className="tabla" aria-label="Tabla de productos">
            <thead>
              <tr>
                <th>ID</th>
                <th>Producto</th>
                <th>Categoría</th>
                <th className="num">Precio</th>
                <th className="num">Stock</th>
                <th className="num">Valor Total</th>
                <th>Estado</th>
                <th>Acciones</th>
              </tr>
            </thead>
            <tbody>
              {productos.map((prod) => {
                const estaAgotado = prod.stock <= 0;
                return (
                  <tr key={prod.id}>
                    <td>#{prod.id}</td>
                    <td><strong>{prod.nombre}</strong></td>
                    <td>{prod.categoria}</td>
                    <td className="num">{formatearMoneda(prod.precio)}</td>
                    <td className="num">{prod.stock}</td>
                    <td className="num">{formatearMoneda(prod.precio * prod.stock)}</td>
                    <td><span className={`insignia ${prod.badge}`}>{prod.estado}</span></td>
                    <td>
                      <button
                        type="button"
                        className="btn btn-secundario btn-sm"
                        disabled={estaAgotado}
                        title={estaAgotado ? 'No se puede descontar: producto agotado' : `Descontar stock de ${prod.nombre}`}
                        aria-label={`Descontar stock de ${prod.nombre}`}
                        aria-describedby={estaAgotado ? `motivo-agotado-${prod.id}` : undefined}
                        onClick={() => descontarStock(prod.id)}
                      >
                        Descontar
                      </button>
                      {estaAgotado && (
                        <span id={`motivo-agotado-${prod.id}`} style={{ display: 'none' }}>
                          No se puede descontar stock porque el producto está agotado
                        </span>
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </section>

      {/* Sección 5: Estado Vacío y Spinner de Carga */}
      <div className="rejilla rejilla-2">
        <section className="tarjeta">
          <div className="tarjeta-cabecera">
            <h2 className="tarjeta-titulo">5. Estado Vacío (.estado-vacio)</h2>
          </div>
          <div className="estado-vacio">
            <div className="estado-vacio-icono">📦</div>
            <h3 className="estado-vacio-titulo">No hay productos registrados</h3>
            <p className="estado-vacio-desc">
              Comienza añadiendo tu primer producto al inventario mediante el formulario superior.
            </p>
            <button type="button" className="btn btn-primario btn-sm">Dar de alta producto</button>
          </div>
        </section>

        <section className="tarjeta">
          <div className="tarjeta-cabecera">
            <h2 className="tarjeta-titulo">6. Indicador de Carga (.spinner)</h2>
          </div>
          <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--espacio-4)', justifyContent: 'center', minHeight: '200px' }}>
            <div className="cargando">
              <span className="spinner spinner-sm" aria-hidden="true" />
              <span>Cargando datos secundarios (.spinner-sm)...</span>
            </div>

            <div className="cargando">
              <span className="spinner" aria-hidden="true" />
              <span>Consultando inventario en tiempo real...</span>
            </div>

            <div className="cargando">
              <span className="spinner spinner-lg" aria-hidden="true" />
              <span style={{ fontSize: 'var(--texto-base)', fontWeight: 'var(--peso-medio)' }}>Procesando solicitud...</span>
            </div>

            <div style={{ marginTop: 'var(--espacio-2)' }}>
              <button
                type="button"
                className="btn btn-secundario"
                disabled={cargando}
                onClick={() => {
                  setCargando(true);
                  setTimeout(() => setCargando(false), 2000);
                }}
              >
                {cargando ? (
                  <>
                    <span className="spinner spinner-sm" aria-hidden="true" />
                    <span>Guardando...</span>
                  </>
                ) : (
                  'Simular acción de carga'
                )}
              </button>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}

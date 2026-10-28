import React, { useEffect, useState } from 'react';
import { Pagina } from '../../components/layout/Pagina.jsx';
import { Seccion } from '../../components/layout/Seccion.jsx';
import { Metricas } from '../../components/layout/Metricas.jsx';
import { NavPatrones } from '../../components/layout/NavPatrones.jsx';
import { CampoSelect } from '../../components/layout/CampoSelect.jsx';
import { TablaRecurso } from '../../components/layout/TablaRecurso.jsx';
import { Dialogo } from '../../components/layout/Dialogo.jsx';
import { Icono } from '../../components/icons/Icono.jsx';
import { useConfirmar } from '../../components/app/Interaccion.jsx';
import { useRecurso } from '../../hooks/useRecurso.js';
import { useFormulario } from '../../hooks/useFormulario.js';
import { crearFuenteMemoria } from '../../lib/fuenteMemoria.js';
import { formatearMoneda } from '../../lib/formato.js';

// Patrón de gestión completa (CRUD): métricas, alta, listado con búsqueda, filtro, orden y paginación,
// edición en un diálogo, eliminación con confirmación, avisos y exportación.
// En una app real la fuente es recursoApi('/api/clientes') y el backend usa crearRecurso (lib/recurso.js);
// aquí se usa una fuente en memoria para que el patrón funcione sin backend.

const PROVINCIAS = ['San José', 'Alajuela', 'Cartago', 'Heredia', 'Guanacaste', 'Puntarenas', 'Limón'];

function validarCliente(v) {
  return {
    nombre: !String(v.nombre || '').trim() ? 'El nombre es obligatorio' : null,
    correo: v.correo && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(v.correo) ? 'El correo no es válido' : null,
    provincia: !v.provincia ? 'Selecciona una provincia' : null,
    saldo: v.saldo === '' || Number(v.saldo) < 0 || Number.isNaN(Number(v.saldo)) ? 'El saldo debe ser 0 o más' : null,
  };
}

const NOMBRES = ['Sofía Jiménez', 'Andrés Vargas', 'Valeria Rojas', 'Diego Solano', 'Camila Mora', 'Mateo Alfaro', 'Isabella Chaves', 'Sebastián Quesada', 'Mariana Ulate', 'Gabriel Brenes', 'Lucía Salas', 'Daniel Castro', 'Fernanda Arias', 'Tomás Villalobos'];
const fuente = crearFuenteMemoria(
  NOMBRES.map((nombre, i) => ({
    id: i + 1,
    nombre,
    correo: `${nombre.split(' ')[0].normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase()}@correo.cr`,
    provincia: PROVINCIAS[i % PROVINCIAS.length],
    saldo: ((i * 37) % 11) * 25000,
  })),
  { buscarEn: ['nombre', 'correo', 'provincia'], validar: validarCliente, demora: 250 },
);

const VACIO = { nombre: '', correo: '', provincia: '', saldo: '0' };
const opcionesProvincia = PROVINCIAS.map((p) => ({ value: p, label: p }));

function FormularioCliente({ inicial, textoBoton, onGuardar, onCancelar }) {
  const f = useFormulario({ inicial, validar: validarCliente });
  const enviar = f.enviar(async (valores) => {
    await onGuardar({ ...valores, saldo: Number(valores.saldo) });
    if (!onCancelar) f.reiniciar(VACIO);
  });

  return (
    <form className="formulario" onSubmit={enviar} noValidate>
      <div className="rejilla rejilla-2">
        <div className="campo">
          <label className="etiqueta" htmlFor={`${textoBoton}-nombre`}>Nombre<span className="campo-requerido" aria-hidden="true">*</span></label>
          <input id={`${textoBoton}-nombre`} className="input" value={f.valores.nombre} onChange={f.cambiar('nombre')} aria-invalid={Boolean(f.errores.nombre)} aria-describedby={f.errores.nombre ? `${textoBoton}-nombre-error` : undefined} />
          {f.errores.nombre && <span id={`${textoBoton}-nombre-error`} className="mensaje-error" role="alert">{f.errores.nombre}</span>}
        </div>
        <div className="campo">
          <label className="etiqueta" htmlFor={`${textoBoton}-correo`}>Correo</label>
          <input id={`${textoBoton}-correo`} type="email" className="input" value={f.valores.correo} onChange={f.cambiar('correo')} aria-invalid={Boolean(f.errores.correo)} aria-describedby={f.errores.correo ? `${textoBoton}-correo-error` : undefined} />
          {f.errores.correo && <span id={`${textoBoton}-correo-error`} className="mensaje-error" role="alert">{f.errores.correo}</span>}
        </div>
        <CampoSelect label="Provincia" required opciones={opcionesProvincia} value={f.valores.provincia} onChange={f.cambiar('provincia')} error={f.errores.provincia} />
        <div className="campo">
          <label className="etiqueta" htmlFor={`${textoBoton}-saldo`}>Saldo (₡)</label>
          <input id={`${textoBoton}-saldo`} type="number" min="0" step="1000" className="input" value={f.valores.saldo} onChange={f.cambiar('saldo')} aria-invalid={Boolean(f.errores.saldo)} aria-describedby={f.errores.saldo ? `${textoBoton}-saldo-error` : undefined} />
          {f.errores.saldo && <span id={`${textoBoton}-saldo-error`} className="mensaje-error" role="alert">{f.errores.saldo}</span>}
        </div>
      </div>
      <div className="tarjeta-pie">
        {onCancelar && <button type="button" className="btn btn-secundario" onClick={onCancelar}>Cancelar</button>}
        <button type="submit" className="btn btn-primario" disabled={f.enviando}>
          {f.enviando ? 'Guardando…' : textoBoton}
        </button>
      </div>
    </form>
  );
}

export default function PatronCrud() {
  const clientes = useRecurso(fuente, { nombre: 'Cliente', porPagina: 6, ordenInicial: 'nombre' });
  const confirmar = useConfirmar();
  const [editando, setEditando] = useState(null);
  const [resumen, setResumen] = useState({ total: 0, saldo: 0, conSaldo: 0, provincias: 0 });

  useEffect(() => {
    fuente.todos().then((todos) => setResumen({
      total: todos.length,
      saldo: todos.reduce((s, c) => s + c.saldo, 0),
      conSaldo: todos.filter((c) => c.saldo > 0).length,
      provincias: new Set(todos.map((c) => c.provincia)).size,
    }));
  }, [clientes.datos]);

  async function eliminar(cliente) {
    const ok = await confirmar({
      titulo: `¿Eliminar a ${cliente.nombre}?`,
      mensaje: 'Esta acción no se puede deshacer.',
      textoConfirmar: 'Eliminar',
      peligro: true,
    });
    if (ok) await clientes.eliminar(cliente.id);
  }

  return (
    <Pagina titulo="Clientes" descripcion="Patrón de gestión completa: alta, búsqueda, filtros, orden, paginación, edición, eliminación y avisos.">
      <NavPatrones />

      <Metricas metricas={[
        { etiqueta: 'Clientes', valor: String(resumen.total), icono: 'usuarios', tono: 'acento' },
        { etiqueta: 'Saldo por cobrar', valor: formatearMoneda(resumen.saldo), icono: 'dinero', tono: 'aviso' },
        { etiqueta: 'Con saldo pendiente', valor: String(resumen.conSaldo), icono: 'alerta', tono: 'error' },
        { etiqueta: 'Provincias', valor: String(resumen.provincias), icono: 'etiqueta', tono: 'exito' },
      ]} />

      <Seccion titulo="Nuevo cliente" subtitulo="Los errores se muestran en cada campo, también los que devuelve el servidor.">
        <FormularioCliente inicial={VACIO} textoBoton="Agregar cliente" onGuardar={clientes.crear} />
      </Seccion>

      <Seccion titulo="Listado de clientes">
        <TablaRecurso
          recurso={clientes}
          etiqueta="Clientes"
          placeholderBusqueda="Buscar por nombre, correo o provincia"
          textoVacio="Agrega el primer cliente con el formulario."
          filtrosExtra={(
            <CampoSelect
              label="Provincia"
              className="tabla-recurso-filtro"
              placeholder="Todas las provincias"
              opciones={opcionesProvincia}
              value={clientes.filtros.provincia || ''}
              onChange={(e) => clientes.filtrar('provincia', e.target.value)}
            />
          )}
          columnas={[
            { clave: 'nombre', titulo: 'Nombre', ordenable: true },
            { clave: 'correo', titulo: 'Correo' },
            { clave: 'provincia', titulo: 'Provincia', ordenable: true },
            { clave: 'saldo', titulo: 'Saldo', ordenable: true, alineacion: 'num', render: (c) => formatearMoneda(c.saldo) },
          ]}
          acciones={(c) => (
            <div className="grupo-botones">
              <button type="button" className="btn btn-sm btn-secundario" onClick={() => setEditando(c)}>
                <Icono nombre="documento" tamano={14} />Editar<span className="sr-only"> a {c.nombre}</span>
              </button>
              <button type="button" className="btn btn-sm btn-peligro" onClick={() => eliminar(c)}>
                Eliminar<span className="sr-only"> a {c.nombre}</span>
              </button>
            </div>
          )}
        />
      </Seccion>

      <Dialogo abierto={editando !== null} titulo="Editar cliente" descripcion={editando?.nombre} onCerrar={() => setEditando(null)}>
        {editando && (
          <FormularioCliente
            inicial={{ ...editando, saldo: String(editando.saldo) }}
            textoBoton="Guardar cambios"
            onGuardar={async (datos) => { await clientes.actualizar(editando.id, datos); setEditando(null); }}
            onCancelar={() => setEditando(null)}
          />
        )}
      </Dialogo>
    </Pagina>
  );
}

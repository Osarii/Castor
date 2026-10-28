import React, { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react';
import { Icono } from '../icons/Icono.jsx';

// Avisos emergentes (toasts) y diálogo de confirmación para toda la app.
// App.jsx envuelve todo con <ProveedorInteraccion>. En las páginas:
//   const avisos = useAvisos();       avisos.exito('Guardado'), avisos.error('No se pudo guardar')
//   const confirmar = useConfirmar(); if (await confirmar({ titulo, mensaje, peligro: true })) { ... }
// Sin proveedor (por ejemplo en pruebas de un componente suelto) los avisos no hacen nada y confirmar
// usa window.confirm.

const Contexto = createContext(null);
let siguienteId = 1;

export function ProveedorInteraccion({ children }) {
  const [avisos, setAvisos] = useState([]);
  const [dialogo, setDialogo] = useState(null);

  const cerrarAviso = useCallback((id) => {
    setAvisos((lista) => lista.map((a) => (a.id === id ? { ...a, saliendo: true } : a)));
    setTimeout(() => setAvisos((lista) => lista.filter((a) => a.id !== id)), 220);
  }, []);

  const mostrar = useCallback((tipo, mensaje, duracion = 4000) => {
    const id = siguienteId++;
    setAvisos((lista) => [...lista.slice(-3), { id, tipo, mensaje }]);
    if (duracion) setTimeout(() => cerrarAviso(id), duracion);
    return id;
  }, [cerrarAviso]);

  const confirmar = useCallback((opciones) => new Promise((resolver) => {
    setDialogo({ ...opciones, resolver });
  }), []);

  const valor = useMemo(() => ({
    avisos: {
      exito: (m, d) => mostrar('exito', m, d),
      error: (m, d) => mostrar('error', m, d ?? 6000),
      info: (m, d) => mostrar('info', m, d),
    },
    confirmar,
  }), [mostrar, confirmar]);

  return (
    <Contexto.Provider value={valor}>
      {children}
      <div className="avisos" aria-live="polite">
        {avisos.map((a) => (
          <div
            key={a.id}
            className={`aviso-emergente aviso-emergente-${a.tipo} ${a.saliendo ? 'saliendo' : ''}`.trim()}
            role={a.tipo === 'error' ? 'alert' : 'status'}
          >
            <Icono nombre={a.tipo === 'error' ? 'alerta' : a.tipo === 'exito' ? 'check' : 'info'} />
            <span className="aviso-emergente-texto">{a.mensaje}</span>
            <button type="button" className="aviso-emergente-cerrar" onClick={() => cerrarAviso(a.id)}>
              <Icono nombre="cerrar" tamano={14} />
              <span className="sr-only">Cerrar aviso</span>
            </button>
          </div>
        ))}
      </div>
      {dialogo && (
        <DialogoConfirmar
          {...dialogo}
          onResponder={(respuesta) => {
            dialogo.resolver(respuesta);
            setDialogo(null);
          }}
        />
      )}
    </Contexto.Provider>
  );
}

function DialogoConfirmar({ titulo = '¿Confirmas esta acción?', mensaje, textoConfirmar = 'Confirmar', textoCancelar = 'Cancelar', peligro = false, onResponder }) {
  const ref = useRef(null);
  useEffect(() => {
    const dialogo = ref.current;
    if (dialogo && typeof dialogo.showModal === 'function' && !dialogo.open) dialogo.showModal();
  }, []);

  return (
    <dialog
      ref={ref}
      className="dialogo"
      aria-labelledby="dialogo-confirmar-titulo"
      onCancel={(e) => { e.preventDefault(); onResponder(false); }}
    >
      <div className="dialogo-cuerpo">
        <span className={`dialogo-icono ${peligro ? 'tono-error' : 'tono-acento'}`}>
          <Icono nombre={peligro ? 'alerta' : 'info'} />
        </span>
        <div>
          <h2 id="dialogo-confirmar-titulo" className="dialogo-titulo">{titulo}</h2>
          {mensaje && <p className="dialogo-mensaje">{mensaje}</p>}
        </div>
      </div>
      <div className="dialogo-acciones">
        <button type="button" className="btn btn-secundario" onClick={() => onResponder(false)} autoFocus>
          {textoCancelar}
        </button>
        <button type="button" className={`btn ${peligro ? 'btn-peligro-solido' : 'btn-primario'}`} onClick={() => onResponder(true)}>
          {textoConfirmar}
        </button>
      </div>
    </dialog>
  );
}

const AVISOS_VACIOS = { exito: () => {}, error: () => {}, info: () => {} };

export function useAvisos() {
  return useContext(Contexto)?.avisos || AVISOS_VACIOS;
}

export function useConfirmar() {
  const contexto = useContext(Contexto);
  return contexto?.confirmar
    || ((opciones) => Promise.resolve(typeof window !== 'undefined' && typeof window.confirm === 'function'
      ? window.confirm(opciones?.mensaje || opciones?.titulo || '¿Confirmas?')
      : true));
}

import React, { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import { authApi, configurarSesion } from '../../services/api.js';
import { useFormulario } from '../../hooks/useFormulario.js';
import { Icono } from '../icons/Icono.jsx';
import { APP } from '../../app/navegacion.js';

// Sesión de usuario con roles. Se activa con APP.autenticacion = true en app/navegacion.js.
//   const { usuario, tieneRol, cerrar } = useSesion();
//   <RutaProtegida roles={['admin']}>…</RutaProtegida>   pide login o muestra «sin permiso»
// El token se guarda en sessionStorage (se borra al cerrar la pestaña) y viaja en cada petición.
const Contexto = createContext(null);
const CLAVE = 'castor.sesion';

function leerGuardada() {
  try {
    return JSON.parse(sessionStorage.getItem(CLAVE) || 'null');
  } catch {
    return null;
  }
}

export function ProveedorSesion({ children, cliente = authApi }) {
  const [sesion, setSesion] = useState(() => leerGuardada());
  const [comprobando, setComprobando] = useState(Boolean(leerGuardada()));

  const cerrarLocal = useCallback(() => {
    try { sessionStorage.removeItem(CLAVE); } catch { /* sin almacenamiento */ }
    configurarSesion({ token: null });
    setSesion(null);
  }, []);

  useEffect(() => {
    configurarSesion({ token: sesion?.token, onExpirar: cerrarLocal });
  }, [sesion, cerrarLocal]);

  // Al recargar, confirma con el backend que el token sigue vigente.
  useEffect(() => {
    const guardada = leerGuardada();
    if (!guardada) return;
    configurarSesion({ token: guardada.token, onExpirar: cerrarLocal });
    cliente.yo()
      .then((usuario) => setSesion({ ...guardada, usuario }))
      .catch(() => cerrarLocal())
      .finally(() => setComprobando(false));
  }, [cliente, cerrarLocal]);

  const iniciar = useCallback(async (correo, clave) => {
    const r = await cliente.login(correo, clave);
    const nueva = { token: r.token, usuario: r.usuario };
    try { sessionStorage.setItem(CLAVE, JSON.stringify(nueva)); } catch { /* sin almacenamiento */ }
    configurarSesion({ token: r.token, onExpirar: cerrarLocal });
    setSesion(nueva);
    return r.usuario;
  }, [cliente, cerrarLocal]);

  const cerrar = useCallback(async () => {
    try { await cliente.logout(); } catch { /* la sesión local se cierra igual */ }
    cerrarLocal();
  }, [cliente, cerrarLocal]);

  const valor = useMemo(() => ({
    usuario: sesion?.usuario || null,
    comprobando,
    iniciar,
    cerrar,
    tieneRol: (...roles) => Boolean(sesion?.usuario && roles.includes(sesion.usuario.rol)),
  }), [sesion, comprobando, iniciar, cerrar]);

  return <Contexto.Provider value={valor}>{children}</Contexto.Provider>;
}

// Sin proveedor (apps sin autenticación) no hay usuario y todos los roles se permiten.
const SIN_SESION = { usuario: null, comprobando: false, iniciar: async () => null, cerrar: async () => {}, tieneRol: () => true, desactivada: true };
export function useSesion() {
  return useContext(Contexto) || SIN_SESION;
}

export function RutaProtegida({ roles, children }) {
  const sesion = useSesion();
  if (sesion.desactivada) return children;
  if (sesion.comprobando) {
    return <div className="estado-datos-cargando cargando" aria-live="polite"><span className="spinner" aria-hidden="true" />Comprobando sesión…</div>;
  }
  if (!sesion.usuario) return <PaginaLogin />;
  if (roles && !sesion.tieneRol(...roles)) {
    return (
      <div className="estado-vacio" role="alert">
        <div className="estado-vacio-icono"><Icono nombre="alerta" /></div>
        <h2 className="estado-vacio-titulo">Sin permiso</h2>
        <p className="estado-vacio-desc">Tu rol no tiene acceso a esta sección.</p>
      </div>
    );
  }
  return children;
}

export function PaginaLogin({ titulo = `Ingresa a ${APP.nombre}`, ayuda }) {
  const { iniciar } = useSesion();
  const [error, setError] = useState(null);
  const f = useFormulario({
    inicial: { correo: '', clave: '' },
    validar: (v) => ({
      correo: !v.correo.trim() ? 'Escribe tu correo' : null,
      clave: !v.clave ? 'Escribe tu contraseña' : null,
    }),
  });

  const enviar = f.enviar(async (v) => {
    setError(null);
    try {
      await iniciar(v.correo.trim(), v.clave);
    } catch (err) {
      setError(err.message);
      throw err;
    }
  });

  return (
    <div className="login">
      <form className="tarjeta login-tarjeta formulario" onSubmit={enviar} noValidate>
        <div className="login-cabecera">
          <span className="app-marca-logo" aria-hidden="true">{APP.nombre.charAt(0).toUpperCase()}</span>
          <h1 className="login-titulo">{titulo}</h1>
          <p className="login-ayuda">{ayuda || 'Usa el correo y la contraseña que te asignaron.'}</p>
        </div>
        {error && <div className="aviso aviso-error" role="alert">{error}</div>}
        <div className="campo">
          <label className="etiqueta" htmlFor="login-correo">Correo</label>
          <input id="login-correo" type="email" autoComplete="username" className="input" value={f.valores.correo} onChange={f.cambiar('correo')} aria-invalid={Boolean(f.errores.correo)} aria-describedby={f.errores.correo ? 'login-correo-error' : undefined} />
          {f.errores.correo && <span id="login-correo-error" className="mensaje-error" role="alert">{f.errores.correo}</span>}
        </div>
        <div className="campo">
          <label className="etiqueta" htmlFor="login-clave">Contraseña</label>
          <input id="login-clave" type="password" autoComplete="current-password" className="input" value={f.valores.clave} onChange={f.cambiar('clave')} aria-invalid={Boolean(f.errores.clave)} aria-describedby={f.errores.clave ? 'login-clave-error' : undefined} />
          {f.errores.clave && <span id="login-clave-error" className="mensaje-error" role="alert">{f.errores.clave}</span>}
        </div>
        <button type="submit" className="btn btn-primario login-boton" disabled={f.enviando}>
          {f.enviando ? 'Ingresando…' : 'Ingresar'}
        </button>
      </form>
    </div>
  );
}

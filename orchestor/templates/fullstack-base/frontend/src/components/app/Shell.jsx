import React, { useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { NavLink, useLocation, useNavigate } from 'react-router-dom';
import { Icono } from '../icons/Icono.jsx';
import { APP, NAVEGACION } from '../../app/navegacion.js';
import { fechaCorta } from '../../lib/saludo.js';
import { useIndicador } from './useIndicador.js';
import { useSesion } from './Sesion.jsx';
import { NAVEGACION_MODULOS } from '../../modulos/index.js';

function iniciales(nombre = '') {
  return nombre.split(/\s+/).filter(Boolean).slice(0, 2).map((p) => p[0].toUpperCase()).join('');
}

// Estructura de la app: barra lateral fija en escritorio y menú desplegable en móvil
// (patrón «vertical layout» de Tabler). Las páginas van dentro como `children`.
function temaInicial() {
  if (typeof document === 'undefined') return 'light';
  const actual = document.documentElement.getAttribute('data-theme');
  if (actual) return actual;
  const prefiereOscuro = typeof window !== 'undefined' && window.matchMedia?.('(prefers-color-scheme: dark)').matches;
  return prefiereOscuro ? 'dark' : 'light';
}

export function Shell({ children }) {
  const [menuAbierto, setMenuAbierto] = useState(false);
  const [tema, setTema] = useState(temaInicial);
  const location = useLocation();

  useEffect(() => {
    setMenuAbierto(false);
  }, [location.pathname]);

  // Transición entre secciones: cualquier enlace interno (Link, NavLink o <a href="/...">) navega
  // dentro de document.startViewTransition, así la página anterior se desvanece y la nueva entra
  // con un fundido. Sin soporte del navegador, la navegación es la normal de React Router.
  const navegar = useNavigate();
  useEffect(() => {
    if (typeof document === 'undefined' || typeof document.startViewTransition !== 'function') return undefined;
    function alHacerClic(evento) {
      if (evento.defaultPrevented || evento.button !== 0 || evento.metaKey || evento.ctrlKey || evento.shiftKey || evento.altKey) return;
      const enlace = evento.target.closest?.('a[href]');
      if (!enlace || enlace.target || enlace.hasAttribute('download')) return;
      const destino = new URL(enlace.href, window.location.href);
      if (destino.origin !== window.location.origin) return;
      const ruta = `${destino.pathname}${destino.search}${destino.hash}`;
      if (ruta === `${window.location.pathname}${window.location.search}${window.location.hash}`) return;
      evento.preventDefault();
      document.startViewTransition(() => {
        flushSync(() => navegar(ruta));
        window.scrollTo(0, 0);
      });
    }
    document.addEventListener('click', alHacerClic, true);
    return () => document.removeEventListener('click', alHacerClic, true);
  }, [navegar]);

  // Las animaciones de tarjetas y gráficos esperan a que el elemento entre en pantalla:
  // se marca con .en-vista al aparecer (también los que se agregan después, como datos cargados).
  const contenidoRef = useRef(null);
  const navRef = useRef(null);
  useIndicador(navRef, '.app-nav-enlace.activo', location.pathname);
  useEffect(() => {
    const raiz = contenidoRef.current;
    if (!raiz) return undefined;
    const selector = '.tarjeta, .grafico, .aviso, .tabla-contenedor';
    if (typeof IntersectionObserver !== 'function') {
      raiz.querySelectorAll(selector).forEach((el) => el.classList.add('en-vista'));
      return undefined;
    }
    const observador = new IntersectionObserver((entradas) => {
      entradas.forEach((entrada) => {
        if (entrada.isIntersecting) {
          entrada.target.classList.add('en-vista');
          observador.unobserve(entrada.target);
        }
      });
    }, { threshold: 0.15 });
    const observarTodo = () => raiz.querySelectorAll(`${selector.split(', ').map((s) => `${s}:not(.en-vista)`).join(', ')}`)
      .forEach((el) => observador.observe(el));
    observarTodo();
    const mutaciones = new MutationObserver(observarTodo);
    mutaciones.observe(raiz, { childList: true, subtree: true });
    return () => {
      observador.disconnect();
      mutaciones.disconnect();
    };
  }, [location.pathname]);

  function alternarTema() {
    const siguiente = tema === 'dark' ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', siguiente);
    setTema(siguiente);
  }

  const inicial = APP.nombre.trim().charAt(0).toUpperCase();
  const sesion = useSesion();
  const persona = sesion.usuario || APP.usuario;
  // Los enlaces con `roles` solo se muestran a quien tenga uno de esos roles.
  const grupos = [...NAVEGACION, ...NAVEGACION_MODULOS]
    .map((grupo) => ({ ...grupo, enlaces: grupo.enlaces.filter((e) => !e.roles || sesion.tieneRol(...e.roles)) }))
    .filter((grupo) => grupo.enlaces.length > 0);

  return (
    <div className="app-shell">
      <header className="app-barra-movil">
        <span className="app-marca">
          <span className="app-marca-logo" aria-hidden="true">{inicial}</span>
          <span className="app-marca-nombre">{APP.nombre}</span>
        </span>
        <button
          type="button"
          className="btn btn-fantasma btn-icono"
          aria-expanded={menuAbierto}
          aria-controls="app-lateral"
          onClick={() => setMenuAbierto((abierto) => !abierto)}
        >
          <Icono nombre={menuAbierto ? 'cerrar' : 'menu'} />
          <span className="sr-only">{menuAbierto ? 'Cerrar menú' : 'Abrir menú'}</span>
        </button>
      </header>

      <aside id="app-lateral" className={`app-lateral ${menuAbierto ? 'abierta' : ''}`.trim()}>
        <div className="app-lateral-cabecera">
          <span className="app-marca">
            <span className="app-marca-logo" aria-hidden="true">{inicial}</span>
            <span className="app-marca-texto">
              <span className="app-marca-nombre">{APP.nombre}</span>
              {APP.descripcion && <span className="app-marca-descripcion">{APP.descripcion}</span>}
            </span>
          </span>
        </div>

        <nav className="app-nav con-indicador" aria-label="Navegación principal" ref={navRef}>
          <span className="indicador-deslizante" aria-hidden="true" />
          {grupos.map((grupo) => (
            <div key={grupo.grupo} className="app-nav-grupo">
              {grupos.length > 1 && <span className="app-nav-grupo-titulo">{grupo.grupo}</span>}
              {grupo.enlaces.map((enlace) => (
                <NavLink
                  key={enlace.to}
                  to={enlace.to}
                  end={Boolean(enlace.exacto)}
                  className={({ isActive }) => `app-nav-enlace ${isActive ? 'activo' : ''}`.trim()}
                >
                  <Icono nombre={enlace.icono} />
                  <span>{enlace.etiqueta}</span>
                </NavLink>
              ))}
            </div>
          ))}
        </nav>

        <div className="app-lateral-pie">
          <button type="button" className="app-nav-enlace" onClick={alternarTema}>
            <Icono nombre={tema === 'dark' ? 'sol' : 'luna'} />
            <span>{tema === 'dark' ? 'Modo claro' : 'Modo oscuro'}</span>
          </button>
          {sesion.usuario && (
            <button type="button" className="app-nav-enlace" onClick={sesion.cerrar}>
              <Icono nombre="flecha" />
              <span>Cerrar sesión</span>
            </button>
          )}
        </div>
      </aside>

      <main className="app-principal">
        <div className="app-barra-superior">
          <span className="app-barra-fecha">
            <Icono nombre="calendario" tamano={16} />
            {fechaCorta()}
          </span>
          {persona && (
            <span className="app-usuario">
              <span className="app-usuario-avatar" aria-hidden="true">{iniciales(persona.nombre)}</span>
              <span className="app-usuario-texto">
                <span className="app-usuario-nombre">{persona.nombre}</span>
                {persona.rol && <span className="app-usuario-rol">{persona.rol}</span>}
              </span>
            </span>
          )}
        </div>
        <div className="app-contenido" key={location.pathname} ref={contenidoRef}>{children}</div>
      </main>
    </div>
  );
}

export default Shell;

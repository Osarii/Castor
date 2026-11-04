import React, { useRef } from 'react';
import { NavLink, useLocation } from 'react-router-dom';
import { useIndicador } from '../app/useIndicador.js';

const PATRONES = [
  { to: '/patrones/listado', etiqueta: 'Listado con alta' },
  { to: '/patrones/detalle', etiqueta: 'Detalle' },
  { to: '/patrones/panel', etiqueta: 'Panel ejecutivo' },
  { to: '/patrones/tabla-datos', etiqueta: 'Tabla de datos' },
  { to: '/patrones/formulario-secciones', etiqueta: 'Formulario en secciones' },
  { to: '/patrones/barra-lateral', etiqueta: 'Barra lateral' },
  { to: '/patrones/tablero', etiqueta: 'Tablero con gráficos' },
  { to: '/patrones/crud', etiqueta: 'Gestión completa' },
  { to: '/patrones/flujo', etiqueta: 'Proceso por etapas' },
  { to: '/patrones/agenda', etiqueta: 'Agenda' },
  { to: '/patrones/login', etiqueta: 'Inicio de sesión' },
  { to: '/patrones/efectos', etiqueta: 'Efectos y paletas' },
];

export function NavPatrones() {
  const navRef = useRef(null);
  const location = useLocation();
  useIndicador(navRef, '.nav-patrones-enlace.activo', location.pathname, 'nav-patrones');

  return (
    <nav className="nav-patrones con-indicador" aria-label="Navegación entre patrones" ref={navRef}>
      <span className="indicador-deslizante" aria-hidden="true" />
      {PATRONES.map((patron) => (
        <NavLink
          key={patron.to}
          to={patron.to}
          className={({ isActive }) => `nav-patrones-enlace ${isActive ? 'activo' : ''}`}
        >
          {patron.etiqueta}
        </NavLink>
      ))}
    </nav>
  );
}

export default NavPatrones;

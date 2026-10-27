import React from 'react';
import { NavLink } from 'react-router-dom';

export function NavPatrones() {
  return (
    <nav className="nav-patrones" aria-label="Navegación entre patrones">
      <NavLink
        to="/patrones/listado"
        className={({ isActive }) => `nav-patrones-enlace ${isActive ? 'activo' : ''}`}
      >
        Listado con alta
      </NavLink>
      <NavLink
        to="/patrones/detalle"
        className={({ isActive }) => `nav-patrones-enlace ${isActive ? 'activo' : ''}`}
      >
        Detalle
      </NavLink>
      <NavLink
        to="/patrones/panel"
        className={({ isActive }) => `nav-patrones-enlace ${isActive ? 'activo' : ''}`}
      >
        Panel ejecutivo
      </NavLink>
      <NavLink
        to="/patrones/tabla-datos"
        className={({ isActive }) => `nav-patrones-enlace ${isActive ? 'activo' : ''}`}
      >
        Tabla de datos
      </NavLink>
      <NavLink
        to="/patrones/formulario-secciones"
        className={({ isActive }) => `nav-patrones-enlace ${isActive ? 'activo' : ''}`}
      >
        Formulario en secciones
      </NavLink>
      <NavLink
        to="/patrones/barra-lateral"
        className={({ isActive }) => `nav-patrones-enlace ${isActive ? 'activo' : ''}`}
      >
        Barra lateral
      </NavLink>
    </nav>
  );
}

export default NavPatrones;

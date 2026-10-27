import React from 'react';
import { BrowserRouter, Routes, Route, NavLink, Link, useLocation } from 'react-router-dom';
import Ejemplo from './pages/Ejemplo.jsx';
import PatronListado from './pages/patrones/PatronListado.jsx';
import PatronDetalle from './pages/patrones/PatronDetalle.jsx';
import PatronPanel from './pages/patrones/PatronPanel.jsx';
import PatronTablaDatos from './pages/patrones/PatronTablaDatos.jsx';
import PatronFormularioSecciones from './pages/patrones/PatronFormularioSecciones.jsx';
import PatronBarraLateral from './pages/patrones/PatronBarraLateral.jsx';

export function Inicio() {
  return (
    <div className="tarjeta">
      <h1>Inicio</h1>
      <p>Bienvenido al proyecto base full-stack de Castor.</p>
      <div className="grupo-botones" style={{ marginTop: 'var(--espacio-4)' }}>
        <Link to="/estilo" className="btn btn-primario">Ver guía de estilo (/estilo)</Link>
        <Link to="/patrones/listado" className="btn btn-secundario">Ver patrones (/patrones)</Link>
        <Link to="/acerca" className="btn btn-secundario">Acerca de</Link>
      </div>
    </div>
  );
}

export function Acerca() {
  return (
    <div className="tarjeta">
      <h1>Acerca</h1>
      <p>Página de información y documentación del proyecto.</p>
    </div>
  );
}

function BarraNavegacion() {
  const location = useLocation();
  const esRutaPatrones = location.pathname.startsWith('/patrones');

  return (
    <header className="nav">
      <div className="nav-interior">
        <span className="nav-marca">Castor App</span>
        <nav className="nav-enlaces" aria-label="Navegación principal">
          <NavLink to="/" end className={({ isActive }) => `nav-enlace ${isActive ? 'activo' : ''}`}>Inicio</NavLink>
          <NavLink to="/acerca" className={({ isActive }) => `nav-enlace ${isActive ? 'activo' : ''}`}>Acerca</NavLink>
          <NavLink to="/estilo" className={({ isActive }) => `nav-enlace ${isActive ? 'activo' : ''}`}>Estilo</NavLink>
          <NavLink
            to="/patrones/listado"
            className={`nav-enlace ${esRutaPatrones ? 'activo' : ''}`}
          >
            Patrones
          </NavLink>
        </nav>
      </div>
    </header>
  );
}

export default function App() {
  return (
    <BrowserRouter>
      <BarraNavegacion />
      <main className="contenedor">
        <Routes>
          <Route path="/" element={<Inicio />} />
          <Route path="/acerca" element={<Acerca />} />
          <Route path="/estilo" element={<Ejemplo />} />
          <Route path="/patrones/listado" element={<PatronListado />} />
          <Route path="/patrones/detalle" element={<PatronDetalle />} />
          <Route path="/patrones/panel" element={<PatronPanel />} />
          <Route path="/patrones/tabla-datos" element={<PatronTablaDatos />} />
          <Route path="/patrones/formulario-secciones" element={<PatronFormularioSecciones />} />
          <Route path="/patrones/barra-lateral" element={<PatronBarraLateral />} />
        </Routes>
      </main>
    </BrowserRouter>
  );
}

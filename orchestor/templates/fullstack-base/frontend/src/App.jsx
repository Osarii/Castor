import React from 'react';
import { BrowserRouter, Routes, Route, NavLink, Link } from 'react-router-dom';
import Ejemplo from './pages/Ejemplo.jsx';

export function Inicio() {
  return (
    <div className="tarjeta">
      <h1>Inicio</h1>
      <p>Bienvenido al proyecto base full-stack de Castor.</p>
      <div className="grupo-botones" style={{ marginTop: 'var(--espacio-4)' }}>
        <Link to="/estilo" className="btn btn-primario">Ver guía de estilo (/estilo)</Link>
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

export default function App() {
  return (
    <BrowserRouter>
      <header className="nav">
        <div className="nav-interior">
          <span className="nav-marca">Castor App</span>
          <nav className="nav-enlaces" aria-label="Navegación principal">
            <NavLink to="/" end className={({ isActive }) => `nav-enlace ${isActive ? 'activo' : ''}`}>Inicio</NavLink>
            <NavLink to="/acerca" className={({ isActive }) => `nav-enlace ${isActive ? 'activo' : ''}`}>Acerca</NavLink>
            <NavLink to="/estilo" className={({ isActive }) => `nav-enlace ${isActive ? 'activo' : ''}`}>Estilo</NavLink>
          </nav>
        </div>
      </header>
      <main className="contenedor">
        <Routes>
          <Route path="/" element={<Inicio />} />
          <Route path="/acerca" element={<Acerca />} />
          <Route path="/estilo" element={<Ejemplo />} />
        </Routes>
      </main>
    </BrowserRouter>
  );
}

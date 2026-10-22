import React from 'react';
import { BrowserRouter, Routes, Route, Link } from 'react-router-dom';

export function Inicio() {
  return (
    <div>
      <h1>Inicio</h1>
      <p>Bienvenido al proyecto base full-stack de Castor.</p>
    </div>
  );
}

export function Acerca() {
  return (
    <div>
      <h1>Acerca</h1>
      <p>Página de información y documentación del proyecto.</p>
    </div>
  );
}

export default function App() {
  return (
    <BrowserRouter>
      <nav>
        <Link to="/">Inicio</Link> | <Link to="/acerca">Acerca</Link>
      </nav>
      <main>
        <Routes>
          <Route path="/" element={<Inicio />} />
          <Route path="/acerca" element={<Acerca />} />
        </Routes>
      </main>
    </BrowserRouter>
  );
}

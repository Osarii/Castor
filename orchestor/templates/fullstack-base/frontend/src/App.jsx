import React from 'react';
import { BrowserRouter, Routes, Route, Link } from 'react-router-dom';
import { Shell } from './components/app/Shell.jsx';
import { Pagina } from './components/layout/Pagina.jsx';
import { Icono } from './components/icons/Icono.jsx';
import { REFERENCIAS_PLANTILLA } from './app/navegacion.js';
import Ejemplo from './pages/Ejemplo.jsx';
import PatronListado from './pages/patrones/PatronListado.jsx';
import PatronDetalle from './pages/patrones/PatronDetalle.jsx';
import PatronPanel from './pages/patrones/PatronPanel.jsx';
import PatronTablaDatos from './pages/patrones/PatronTablaDatos.jsx';
import PatronFormularioSecciones from './pages/patrones/PatronFormularioSecciones.jsx';
import PatronBarraLateral from './pages/patrones/PatronBarraLateral.jsx';
import PatronTablero from './pages/patrones/PatronTablero.jsx';
import PatronCrud from './pages/patrones/PatronCrud.jsx';
import PatronFlujo from './pages/patrones/PatronFlujo.jsx';
import PatronAgenda from './pages/patrones/PatronAgenda.jsx';
import PatronLogin from './pages/patrones/PatronLogin.jsx';
import PatronEfectos from './pages/patrones/PatronEfectos.jsx';
import { ProveedorInteraccion } from './components/app/Interaccion.jsx';
import { ProveedorSesion, RutaProtegida } from './components/app/Sesion.jsx';
import { APP } from './app/navegacion.js';
import { RUTAS_MODULOS, INICIO_MODULOS, SESION_REQUERIDA } from './modulos/index.js';

import { saludoSegunHora, fechaCorta } from './lib/saludo.js';

export function Inicio() {
  return (
    <Pagina titulo="Inicio" descripcion="Bienvenido al proyecto base full-stack de Castor.">
      <div className="tarjeta inicio-saludo">
        <h2 className="tarjeta-titulo">{saludoSegunHora()}</h2>
        <p className="tarjeta-subtitulo">{fechaCorta()} · Resumen de {APP.nombre}</p>
      </div>
      {INICIO_MODULOS.map(({ id, Componente }) => <Componente key={id} />)}
      <div className="inicio-accesos">
        {REFERENCIAS_PLANTILLA.map((ref) => (
          <Link key={ref.to} to={ref.to} className="tarjeta acceso-tarjeta">
            <span className="metrica-icono">
              <Icono nombre={ref.icono} />
            </span>
            <span className="acceso-tarjeta-titulo">
              {ref.etiqueta}
              <Icono nombre="flecha" tamano={16} />
            </span>
            <p>Referencia de la plantilla para construir páginas nuevas.</p>
          </Link>
        ))}
      </div>
    </Pagina>
  );
}

export function Acerca() {
  return (
    <Pagina titulo="Acerca" descripcion="Página de información y documentación del proyecto." />
  );
}

// Con APP.autenticacion = true toda la app pide iniciar sesión (ver components/app/Sesion.jsx).
function ConSesion({ children }) {
  if (!APP.autenticacion && !SESION_REQUERIDA) return children;
  return (
    <ProveedorSesion>
      <RutaProtegida>{children}</RutaProtegida>
    </ProveedorSesion>
  );
}

export default function App() {
  return (
    <BrowserRouter>
      <ProveedorInteraccion>
        <ConSesion>
          <Shell>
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
              <Route path="/patrones/tablero" element={<PatronTablero />} />
              <Route path="/patrones/crud" element={<PatronCrud />} />
              <Route path="/patrones/flujo" element={<PatronFlujo />} />
              <Route path="/patrones/agenda" element={<PatronAgenda />} />
              <Route path="/patrones/login" element={<PatronLogin />} />
              <Route path="/patrones/efectos" element={<PatronEfectos />} />
              {RUTAS_MODULOS.map((r) => <Route key={r.path} path={r.path} element={r.element} />)}
            </Routes>
          </Shell>
        </ConSesion>
      </ProveedorInteraccion>
    </BrowserRouter>
  );
}

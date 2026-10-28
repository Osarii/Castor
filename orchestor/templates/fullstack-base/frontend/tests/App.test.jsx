import { describe, it, expect } from 'vitest';
import { render, screen, fireEvent, within } from '@testing-library/react';
import React from 'react';
import App from '../src/App.jsx';
import Ejemplo from '../src/pages/Ejemplo.jsx';
import { SESION_REQUERIDA } from '../src/modulos/index.js';
import { APP } from '../src/app/navegacion.js';

// Con un módulo que activa la sesión (por ejemplo auth), App muestra primero el inicio de sesión.
const conSesion = SESION_REQUERIDA || APP.autenticacion;

describe('App', () => {
  it.runIf(conSesion)('con sesión obligatoria muestra el inicio de sesión', () => {
    render(<App />);
    expect(screen.getByRole('button', { name: 'Ingresar' })).toBeDefined();
    expect(screen.getByLabelText('Correo')).toBeDefined();
  });

  it.skipIf(conSesion)('renderiza App y comprueba el título de Inicio', () => {
    render(<App />);
    const heading = screen.getByRole('heading', { level: 1, name: /inicio/i });
    expect(heading).toBeDefined();
    expect(heading.textContent).toBe('Inicio');
  });

  it.skipIf(conSesion)('la barra lateral muestra las páginas de la app y no las referencias de la plantilla', () => {
    render(<App />);
    const nav = screen.getByRole('navigation', { name: 'Navegación principal' });
    expect(within(nav).getByRole('link', { name: 'Inicio' })).toBeDefined();
    expect(within(nav).getByRole('link', { name: 'Acerca' })).toBeDefined();
    expect(within(nav).queryByRole('link', { name: /estilo|patrones/i })).toBeNull();
    expect(screen.getByRole('link', { name: /guía de estilo/i })).toBeDefined();
  });

  it.skipIf(conSesion)('el menú móvil se abre y se cierra con su botón', () => {
    render(<App />);
    const boton = screen.getByRole('button', { name: 'Abrir menú' });
    expect(boton.getAttribute('aria-expanded')).toBe('false');
    fireEvent.click(boton);
    expect(screen.getByRole('button', { name: 'Cerrar menú' }).getAttribute('aria-expanded')).toBe('true');
  });

  it('renderiza la página de Ejemplo / guía de estilo con sus componentes principales', () => {
    render(<Ejemplo />);
    expect(screen.getByRole('heading', { level: 1, name: /sistema de diseño castor/i })).toBeDefined();
    expect(screen.getByRole('button', { name: /botón primario/i })).toBeDefined();
    expect(screen.getByRole('button', { name: /botón secundario/i })).toBeDefined();
    expect(screen.getByRole('button', { name: /botón de peligro/i })).toBeDefined();
    expect(screen.getByText(/no hay productos registrados/i)).toBeDefined();
    expect(screen.getByRole('table')).toBeDefined();
  });

  it('permite alternar entre tema oscuro y claro', () => {
    render(<Ejemplo />);
    const btnTema = screen.getByRole('button', { name: /alternar tema/i });
    expect(btnTema).toBeDefined();
    fireEvent.click(btnTema);
    expect(document.documentElement.getAttribute('data-theme')).toBe('light');
    fireEvent.click(btnTema);
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
  });
});

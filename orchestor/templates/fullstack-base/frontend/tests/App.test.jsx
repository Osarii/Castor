import { describe, it, expect } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import React from 'react';
import App from '../src/App.jsx';
import Ejemplo from '../src/pages/Ejemplo.jsx';

describe('App', () => {
  it('renderiza App y comprueba el título de Inicio', () => {
    render(<App />);
    const heading = screen.getByRole('heading', { level: 1, name: /inicio/i });
    expect(heading).toBeDefined();
    expect(heading.textContent).toBe('Inicio');
  });

  it('contiene enlaces de navegación principales incluido Estilo', () => {
    render(<App />);
    expect(screen.getByRole('link', { name: 'Inicio' })).toBeDefined();
    expect(screen.getByRole('link', { name: 'Acerca' })).toBeDefined();
    expect(screen.getByRole('link', { name: 'Estilo' })).toBeDefined();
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

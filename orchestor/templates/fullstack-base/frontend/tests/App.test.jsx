import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import React from 'react';
import App from '../src/App.jsx';

describe('App', () => {
  it('renderiza App y comprueba el título de Inicio', () => {
    render(<App />);
    const heading = screen.getByRole('heading', { level: 1, name: /inicio/i });
    expect(heading).toBeDefined();
    expect(heading.textContent).toBe('Inicio');
  });
});

import { describe, expect, test } from 'bun:test';
import {
  construirTituloSolicitud,
  MAX_TITULO_TRABAJO,
  validarNuevoTitulo,
} from './tituloSolicitud';

describe('construirTituloSolicitud', () => {
  test('usa el negocio cuando está disponible', () => {
    expect(
      construirTituloSolicitud({ nombre: 'Ana Pérez', negocio: 'Ferretería Norte' })
    ).toBe('Solicitud de Ferretería Norte');
  });

  test('usa el nombre cuando falta el negocio', () => {
    expect(construirTituloSolicitud({ nombre: '  Ana Pérez  ', negocio: '   ' })).toBe(
      'Solicitud de Ana Pérez'
    );
  });

  test('usa fecha corta en es-CR cuando faltan negocio y nombre', () => {
    const fecha = new Date(2026, 10, 19); // 19 nov 2026
    const esperado = `Nueva solicitud · ${fecha.toLocaleDateString('es-CR', { day: 'numeric', month: 'short' })}`;
    expect(construirTituloSolicitud({ nombre: '', negocio: '' }, fecha)).toBe(esperado);
    expect(construirTituloSolicitud(null, fecha)).toBe(esperado);
  });
});

describe('validarNuevoTitulo', () => {
  test('rechaza títulos vacíos o de solo espacios', () => {
    expect(validarNuevoTitulo('')).toEqual({
      ok: false,
      error: 'El título no puede estar vacío.',
    });
    expect(validarNuevoTitulo('   \t\n  ')).toEqual({
      ok: false,
      error: 'El título no puede estar vacío.',
    });
  });

  test('limpia espacios sobrantes y acepta entre 1 y 120 caracteres', () => {
    expect(validarNuevoTitulo('   Facturación   mensual   ')).toEqual({
      ok: true,
      titulo: 'Facturación mensual',
    });
    const exacto = 'a'.repeat(MAX_TITULO_TRABAJO);
    expect(validarNuevoTitulo(exacto)).toEqual({ ok: true, titulo: exacto });
  });

  test('rechaza títulos de más de 120 caracteres', () => {
    const largo = 'a'.repeat(MAX_TITULO_TRABAJO + 1);
    const res = validarNuevoTitulo(largo);
    expect(res.ok).toBe(false);
    if (!res.ok) {
      expect(res.error).toContain('120');
    }
  });
});

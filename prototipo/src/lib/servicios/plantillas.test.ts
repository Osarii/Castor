import { describe, expect, test } from 'bun:test';
import { creativos, datosAObjeto, datosDeTrabajo, datosParaManifiesto, estadoDeHuecos, faltantes, type Plantilla } from './plantillas';

const crm: Plantilla = {
  nombre: 'crm-basico', descripcion: '', archivos: [], licencia: true,
  huecos: [
    { nombre: 'empresa.nombre', descripcion: '', origen: 'proyecto', dato: 'empresa.nombre', opcional: false },
    { nombre: 'empresa.rubro', descripcion: '', origen: 'proyecto', dato: 'empresa.rubro', opcional: false },
    { nombre: 'contacto.correo', descripcion: '', origen: 'proyecto', dato: 'contacto.correo', opcional: true },
    { nombre: 'hero.titulo', descripcion: '', origen: 'redactar', dato: null, opcional: false },
  ],
};
const trabajo = { sector: 'Comercio', empresario: { nombre: 'Marta', calificacion: 0, trabajos: 0 } } as Parameters<typeof datosDeTrabajo>[0];

describe('plantillas: huecos y datos del proyecto', () => {
  test('solo toma del trabajo lo que existe', () => {
    expect(datosDeTrabajo(trabajo)).toEqual({ 'empresa.rubro': 'Comercio', 'contacto.nombre': 'Marta' });
  });
  test('marca como falta lo obligatorio sin dato y no inventa nada', () => {
    const e = estadoDeHuecos(crm, datosDeTrabajo(trabajo), {});
    expect(e.map((x) => x.estado)).toEqual(['falta', 'listo', 'opcional', 'redactar']);
    expect(faltantes(e).map((x) => x.hueco.nombre)).toEqual(['empresa.nombre']);
    expect(creativos(e).map((x) => x.hueco.nombre)).toEqual(['hero.titulo']);
  });
  test('lo que completa el FDE cubre el faltante, pero el dato del trabajo manda', () => {
    const e = estadoDeHuecos(crm, datosDeTrabajo(trabajo), { 'empresa.nombre': ' Taller Díaz ', 'empresa.rubro': 'otro' });
    expect(e[0]).toMatchObject({ estado: 'listo', valor: 'Taller Díaz', fuente: 'fde' });
    expect(e[1]).toMatchObject({ valor: 'Comercio', fuente: 'trabajo' });
    expect(faltantes(e)).toHaveLength(0);
  });
  test('anida los datos para el manifiesto y omite los vacíos', () => {
    expect(datosAObjeto({ 'contacto.correo': 'a@b.c', 'contacto.nombre': 'M', 'empresa.nombre': '  ' })).toEqual({
      contacto: { correo: 'a@b.c', nombre: 'M' },
    });
    expect(datosParaManifiesto({ 'empresa.rubro': 'Comercio' }, { 'empresa.nombre': 'T', 'empresa.rubro': 'x' })).toEqual({
      empresa: { nombre: 'T', rubro: 'Comercio' },
    });
  });
});

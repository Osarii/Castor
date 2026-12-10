import { expect, test } from 'bun:test';
import { principalDeshabilitadoNuevaTarea, type DatosNuevaTarea } from '../../layout/nuevaTareaModelo';
import { errorDatosNegocio, pedidoConDatosNegocio } from './datosNegocioModelo';

const nombre = { clave: 'nombre_negocio', pregunta: '¿Cómo se llama el negocio o la marca?', obligatorio: true };
const telefono = { clave: 'telefono', pregunta: '¿Cuál es el teléfono?', obligatorio: false };

function botonDeshabilitado(respuesta: string, planListo = false): boolean {
  const faltaPlan = errorDatosNegocio([nombre, telefono], { nombre_negocio: respuesta });
  const datos: DatosNuevaTarea = {
    crearProyecto: true, proyectoId: '', titulo: 'Landing', repo: '/repo', criterio: 'Tienda de ropa',
    estadoCarpeta: 'repositorio', deteccion: 'lista', faltaPlan, planListo, planificando: false,
    creando: false, puedePlanificar: !faltaPlan, puedeCrear: planListo && !faltaPlan,
  };
  return principalDeshabilitadoNuevaTarea(datos);
}

test('el botón bloquea planificar y crear si falta el nombre', () => {
  expect(botonDeshabilitado('  ')).toBe(true);
  expect(botonDeshabilitado('', true)).toBe(true);
  expect(errorDatosNegocio([nombre], {})).toContain(nombre.pregunta);
});

test('el botón habilita planificar y crear con un nombre válido y permite dejar el teléfono vacío', () => {
  expect(botonDeshabilitado('  Casa Brisa  ')).toBe(false);
  expect(botonDeshabilitado('Casa Brisa', true)).toBe(false);
  expect(botonDeshabilitado('x'.repeat(81))).toBe(true);
  expect(errorDatosNegocio([telefono], {})).toBe('');
});

test('el pedido final incorpora los datos y reemplaza solo las marcas contestadas', () => {
  const pedido = 'Portada con catálogo.\n- **Nombre de la marca:** «POR CONFIRMAR»\n- Teléfono: por confirmar';
  const final = pedidoConDatosNegocio(pedido, [nombre, telefono], { nombre_negocio: '  Casa Brisa  ' });
  expect(final).toStartWith('## Datos del negocio\n- Nombre del negocio: Casa Brisa\n- Teléfono: por confirmar\n');
  expect(final).toContain('Portada con catálogo.');
  expect(final).not.toContain('POR CONFIRMAR');
  expect(final).toContain('**Nombre de la marca:** Casa Brisa');
  expect(final.match(/Teléfono: por confirmar/g)).toHaveLength(2);
  expect(pedidoConDatosNegocio(pedido, [], {})).toBe(pedido);
});

test('la revisión aplica la validación en ambos botones y usa el pedido completo para planificar y crear', async () => {
  const revision = await Bun.file(new URL('./FasesPrevistas.svelte', import.meta.url)).text();
  const ventana = await Bun.file(new URL('../../layout/NuevaTarea.svelte', import.meta.url)).text();
  expect(revision).toContain('!faltaNegocio && fases.length > 0 && textoPlan === planificado');
  expect(revision).toContain('if (faltaNegocio) return faltaNegocio');
  expect(revision).toContain('disabled={!puedeCrear}');
  expect(revision).toContain('const texto = mejorar ? prompt.trim() : textoPlan');
  expect(revision).toContain('prompt: planificado');
  expect(ventana).toContain('disabled={principalDeshabilitado}');
  expect(ventana).toContain('crearObjetivoPorFases(revision.prompt');
});

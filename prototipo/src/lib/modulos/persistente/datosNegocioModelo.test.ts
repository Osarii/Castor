import { expect, test } from 'bun:test';
import { principalDeshabilitadoNuevaTarea, type DatosNuevaTarea } from '../../layout/nuevaTareaModelo';
import { DECIDE_QUIMERA, errorDatosNegocio, pedidoConDatosNegocio } from './datosNegocioModelo';

const nombre = { clave: 'nombre_negocio', pregunta: '¿Cómo se llama el negocio o la marca?', obligatorio: true };
const telefono = { clave: 'telefono', pregunta: '¿Cuál es el teléfono?', obligatorio: false };

function botonDeshabilitado(respuesta: string, planListo = false, respuestaTelefono = ''): boolean {
  const faltaPlan = errorDatosNegocio([nombre, telefono], { nombre_negocio: respuesta, telefono: respuestaTelefono });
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

test('cada pregunta exige respuesta o delegación aunque se haya marcado opcional', () => {
  expect(botonDeshabilitado('  Casa Brisa  ')).toBe(true);
  expect(botonDeshabilitado('Casa Brisa', true)).toBe(true);
  expect(botonDeshabilitado('x'.repeat(4001))).toBe(true);
  expect(errorDatosNegocio([telefono], {})).toContain('Que Quimera lo decida');
  expect(errorDatosNegocio([nombre, telefono], { nombre_negocio: 'Casa Brisa', telefono: DECIDE_QUIMERA })).toBe('');
  expect(botonDeshabilitado('Casa Brisa', true, DECIDE_QUIMERA)).toBe(false);
  expect(botonDeshabilitado('Casa Brisa', true, '2222-2222')).toBe(false);
});

test('el pedido final incorpora los datos y reemplaza solo las marcas contestadas', () => {
  const pedido = 'Portada con catálogo.\n- **Nombre de la marca:** «POR CONFIRMAR»\n- Teléfono: por confirmar';
  const final = pedidoConDatosNegocio(pedido, [nombre, telefono], { nombre_negocio: '  Casa Brisa  ', telefono: '2222-2222' });
  expect(final).toStartWith('## Datos del negocio\n- Nombre del negocio: Casa Brisa\n- Teléfono: 2222-2222\n');
  expect(final).toContain('Portada con catálogo.');
  expect(final).not.toContain('POR CONFIRMAR');
  expect(final).toContain('**Nombre de la marca:** Casa Brisa');
  expect(final).not.toContain('por confirmar');
  expect(pedidoConDatosNegocio(pedido, [], {})).toBe(pedido);
});

test('Mini Tickets bloquea una pregunta opcional abierta y registra la delegación explícita', () => {
  const dato = { clave: 'tickets', pregunta: '¿Qué contenido y soluciones tienen los 10 tickets?', obligatorio: false };
  const pedido = 'Crear 10 tickets fijos con tres opciones y una sola correcta por ticket.';
  expect(errorDatosNegocio([dato], {})).toContain(dato.pregunta);
  expect(errorDatosNegocio([dato], { tickets: '  ' })).not.toBe('');
  const respuestas = { tickets: DECIDE_QUIMERA };
  expect(errorDatosNegocio([dato], respuestas)).toBe('');
  const plan = pedidoConDatosNegocio(pedido, [dato], respuestas);
  expect(plan).toContain('La persona eligió que Quimera lo decida');
  expect(plan).toContain('Crea contenido realista');
  expect(plan).toContain('cantidad, campos completos, elementos sin repetirse y pruebas');
  expect(plan).toContain(pedido);
  expect(plan).toContain(dato.pregunta);
  expect(plan).not.toContain('por confirmar');
  expect(errorDatosNegocio([dato], { tickets: 'Incluir problemas de acceso, correo e impresión.' })).toBe('');
  expect(errorDatosNegocio([dato], { tickets: 'Incluir asuntos y soluciones distintas.\n'.repeat(10) })).toBe('');
});

test('el plan conserva la pregunta del coordinador junto con su respuesta', () => {
  const dato = { clave: 'pregunta_planificador', pregunta: '¿Qué categorías deben tener los tickets?', obligatorio: true };
  const pedido = 'Crear Mini Tickets';
  expect(errorDatosNegocio([dato], {})).not.toBe('');
  const respuesta = { pregunta_planificador: 'Acceso, correo e impresión' };
  expect(errorDatosNegocio([dato], respuesta)).toBe('');
  expect(pedidoConDatosNegocio(pedido, [dato], respuesta)).toContain(`${dato.pregunta}: Acceso, correo e impresión`);
  expect(pedidoConDatosNegocio(pedido, [dato], { pregunta_planificador: DECIDE_QUIMERA }))
    .toContain(`${dato.pregunta}: La persona eligió que Quimera lo decida`);
});

test('la revisión aplica la validación en ambos botones y usa el pedido completo para planificar y crear', async () => {
  const revision = await Bun.file(new URL('./FasesPrevistas.svelte', import.meta.url)).text();
  const ventana = await Bun.file(new URL('../../layout/NuevaTarea.svelte', import.meta.url)).text();
  expect(revision).toContain('!faltaNegocio && fases.length > 0 && textoPlan === planificado');
  expect(revision).toContain('if (faltaNegocio) return faltaNegocio');
  expect(revision).toContain('disabled={!puedeCrear}');
  expect(revision).toContain('const texto = mejorar ? prompt.trim() : textoPlan');
  expect(revision).toContain('prompt: planificado');
  expect(revision).toContain('errorDatosNegocio(preguntasPlan, respuestasNegocio)');
  expect(revision).toContain('pedidoConDatosNegocio(textoBase, preguntasPlan, respuestasNegocio)');
  expect(revision).toContain("pregunta_planificador: ''");
  expect(revision).toContain('Que Quimera lo decida</button>');
  expect(revision).toContain('onclick={() => (aceptado = original)}');
  expect(ventana).toContain('disabled={principalDeshabilitado}');
  expect(ventana).toContain('crearObjetivoPorFases(revision.prompt');
});

// Datos de ejemplo de Castor Trabajos (alineados con docs/castor-trabajos-maqueta.html).
import type { PerfilFde, SectorTrabajo, Trabajo } from '$lib/tipos';

export const SECTORES_TRABAJO: readonly ('Todos' | SectorTrabajo)[] = [
  'Todos',
  'Comercio',
  'Salud',
  'Logística',
  'Servicios',
];

export const trabajosIniciales: Trabajo[] = [
  {
    id: 'ferreteria-inventario',
    titulo: 'Inventario y ventas conectados en una ferretería',
    sector: 'Comercio',
    publicado: 'Hace 2 h',
    encaje: 92,
    resumenCorto:
      'Hoy todo vive en un Excel que se actualiza los viernes. Quieren descontar al cobrar y ver existencias al día.',
    resumenCompleto:
      'Quieren dejar de depender de un Excel. Al cobrar una venta, la cantidad vendida debe descontarse del inventario. Hoy lo actualiza una persona cada viernes y a veces se pisan los cambios.',
    requisitos: 51,
    requisitosCumplidos: 18,
    porAclarar: 2,
    contradicciones: [
      'Contradicción: ¿se actualiza viernes o miércoles?',
      'Plazo de crédito sin definir',
    ],
    fueraDeAlcance: ['Fuera de alcance: facturación electrónica'],
    presupuestoMin: 900,
    presupuestoMax: 1400,
    estado: 'abierto',
    empresario: { nombre: 'Ferretería Los Álamos', calificacion: 4.5, trabajos: 6 },
    hitos: [
      {
        id: 'h1',
        numero: 1,
        titulo: 'Levantamiento y diseño',
        monto: 300,
        nota: 'se libera al aprobar el diseño',
        estado: 'en_revision',
        entregables: [
          'Flujo de cobro con descuento automático de existencias.',
          'Estructura de catálogo de productos y alertas de mínimo.',
          'Aclaraciones del brief resueltas (2 de 2).',
        ],
        archivo: { nombre: 'Diseno-inventario-v1.pdf', detalle: 'Subido hoy a las 11:05 · 1.4 MB' },
      },
      {
        id: 'h2',
        numero: 2,
        titulo: 'Inventario conectado a ventas',
        monto: 700,
        nota: 'en custodia',
        estado: 'pendiente',
      },
      {
        id: 'h3',
        numero: 3,
        titulo: 'Capacitación y entrega',
        monto: 400,
        nota: 'en custodia',
        estado: 'pendiente',
      },
    ],
    mensajes: [
      {
        id: 'm1',
        quien: 'fde',
        autor: 'Ana Mora',
        hora: '09:14',
        texto:
          'Hola Carlos, ya revisé el brief y la hoja de cálculo actual. ¿Confirmamos que las actualizaciones las hacen los miércoles y no los viernes?',
      },
      {
        id: 'm2',
        quien: 'emp',
        autor: 'Tú',
        hora: '09:22',
        texto:
          'Hola Ana. Sí, lo movimos a los miércoles por la tarde. Sobre el crédito, damos 30 días a clientes frecuentes.',
      },
      {
        id: 'm3',
        quien: 'sistema',
        texto: 'Castor marcó 2 aclaraciones del brief como resueltas',
      },
      {
        id: 'm4',
        quien: 'fde',
        autor: 'Ana Mora',
        hora: '11:05',
        texto:
          'Perfecto, con eso queda cerrado el levantamiento. Subí el prototipo de pantallas y el diagrama de inventario para el Hito 1.',
        adjunto: { nombre: 'Diseno-inventario-v1.pdf', detalle: 'Entregable Hito 1 · 1.4 MB' },
      },
    ],
  },
  {
    id: 'clinica-citas',
    titulo: 'Agenda de citas y recordatorios para una clínica',
    sector: 'Salud',
    publicado: 'Hace 1 día',
    encaje: 74,
    resumenCorto: 'Citas por WhatsApp sin registro. Se pierden pacientes y hay choques de horario.',
    resumenCompleto:
      'La recepción agenda citas por WhatsApp y libreta. Buscan un calendario centralizado con recordatorios automáticos 24 horas antes para reducir ausencias y choques entre consultorios.',
    requisitos: 23,
    requisitosCumplidos: 0,
    porAclarar: 0,
    contradicciones: ['Confirmar si los recordatorios salen por correo o mensajería'],
    fueraDeAlcance: ['Fuera de alcance: expediente clínico completo'],
    presupuestoMin: 600,
    presupuestoMax: 900,
    estado: 'abierto',
    empresario: { nombre: 'Clínica San Lucas', calificacion: 4.7, trabajos: 3 },
    hitos: [
      { id: 'c1', numero: 1, titulo: 'Agenda y reglas de horarios', monto: 400, estado: 'pendiente' },
      { id: 'c2', numero: 2, titulo: 'Recordatorios y puesta en marcha', monto: 500, estado: 'pendiente' },
    ],
    mensajes: [],
  },
  {
    id: 'distribuidora-entregas',
    titulo: 'Seguimiento de entregas de una distribuidora',
    sector: 'Logística',
    publicado: 'Hace 3 días',
    encaje: 61,
    resumenCorto:
      'Necesitan saber en qué ruta va cada pedido y registrar prueba de entrega sin llamadas al chofer.',
    resumenCompleto:
      'Despachan 120 pedidos diarios en cuatro rutas. Hoy llaman por teléfono a los conductores para saber si un pedido llegó. Quieren un tablero simple por ruta con confirmación de recepción.',
    requisitos: 34,
    requisitosCumplidos: 0,
    porAclarar: 1,
    contradicciones: ['Definir si los conductores usan teléfono personal o de la empresa'],
    fueraDeAlcance: ['Fuera de alcance: rastreo GPS en tiempo real'],
    presupuestoMin: 1200,
    presupuestoMax: 2000,
    estado: 'abierto',
    empresario: { nombre: 'Distribuidora El Valle', calificacion: 4.3, trabajos: 4 },
    hitos: [
      { id: 'd1', numero: 1, titulo: 'Mapa de rutas y estados', monto: 400, estado: 'pendiente' },
      { id: 'd2', numero: 2, titulo: 'Registro de entrega móvil', monto: 700, estado: 'pendiente' },
      { id: 'd3', numero: 3, titulo: 'Tablero de despacho', monto: 500, estado: 'pendiente' },
      { id: 'd4', numero: 4, titulo: 'Pruebas en campo y cierre', monto: 400, estado: 'pendiente' },
    ],
    mensajes: [],
  },
];

export const perfilFdeInicial: PerfilFde = {
  id: 'fde-ana-mora',
  nombre: 'Ana Mora',
  iniciales: 'AM',
  verificado: true,
  especialidad: 'Comercio y logística',
  pais: 'Costa Rica',
  idiomas: ['Español', 'inglés'],
  puntuacion: 4.8,
  nivel: 'Nivel Experto',
  senales: [
    { etiqueta: 'Calificación del empresario', valor: '4.9', porcentaje: 98 },
    { etiqueta: 'Entregas a tiempo', valor: '94%', porcentaje: 94 },
    { etiqueta: 'Requisitos cumplidos', valor: '97%', porcentaje: 97 },
    { etiqueta: 'Experiencia en comercio', valor: '11 trabajos', porcentaje: 80 },
    { etiqueta: 'Disputas', valor: '0', porcentaje: 100 },
  ],
  recientes: [
    { titulo: 'Control de existencias', sector: 'Comercio', estrellas: 5, nota: 'a tiempo' },
    { titulo: 'Rutas de reparto', sector: 'Logística', estrellas: 5 },
    { titulo: 'Citas para una clínica', sector: 'Salud', estrellas: 4 },
  ],
};

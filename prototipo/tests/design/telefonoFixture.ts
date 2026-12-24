// Trabajos, avisos y equipos ficticios para las pantallas de Teléfono.
import { configurarServicios } from '../../src/lib/servicios';
import { configurarServicioAuthEscritorio } from '../../src/lib/estado/authEscritorio.svelte';

// El ensayo nunca sale de esta compu.
const local = window.fetch.bind(window);
window.fetch = async (destino, opciones) => {
  const url = new URL(destino instanceof Request ? destino.url : destino, location.href);
  return url.origin === location.origin ? local(destino, opciones) : new Response('[]', { status: 200, headers: { 'content-type': 'application/json' } });
};

const trabajo = (id: string, titulo: string, extra: object) => ({
  id, titulo, sector: 'Comercio', publicado: 'hoy', encaje: 90, resumenCorto: 'Los pedidos de la mañana entran solos y se avisan por WhatsApp.', resumenCompleto: '', requisitos: 4, requisitosCumplidos: 2, porAclarar: 1,
  contradicciones: ['Falta confirmar el horario de los domingos.'], fueraDeAlcance: [], presupuestoMin: 400, presupuestoMax: 900, estado: 'en_curso', estadoDb: 'en_marcha', fdeId: 'f', reparacionesUsadas: 1,
  empresario: { id: 'e', nombre: 'Marta Solano', negocio: 'Panadería El Trigo', calificacion: 4.6, trabajos: 3 },
  hitos: [['Pedidos', 'aprobado'], ['Avisos', 'aprobado'], ['Pagos', 'en_revision'], ['Reportes', 'pendiente']].map(([t, estado], i) => ({ id: `h${i}`, numero: i + 1, titulo: t, monto: 150, estado })),
  mensajes: [{ id: 'm1', quien: 'emp', hora: '9:10', texto: '¿Se puede avisar también cuando el pedido sale?' }, { id: 'm2', quien: 'sistema', hora: '9:32', texto: 'Se agregó el aviso de salida al hito 2.' }, { id: 'm3', quien: 'fde', hora: '10:05', texto: 'Probalo con el pedido de mañana.', adjunto: { nombre: 'pedido.pdf', detalle: '80 KB' } }],
  ultimoEvento: 'Se agregó el aviso de salida · 9:32', ...extra,
});

export function prepararTelefono(caso: string) {
  const vacio = caso === 'vacio', fallar = () => { throw new Error('El servidor de trabajos no respondió.'); };
  const lista: any[] = vacio ? [] : [
    trabajo('a1b2c3d4-1', 'Pedidos diarios conectados', { fijado: true }),
    trabajo('b7c8d9e0-2', 'Citas de la clínica con recordatorios y lista de espera', { sector: 'Salud', estado: caso === 'normal' ? 'pausado' : 'en_curso', estadoDb: caso === 'normal' ? 'pausado' : 'en_marcha', esperandoFde: caso === 'normal', reparacionesUsadas: 3 }),
    trabajo('c1d2e3f4-3', 'Rutas de entrega', { sector: 'Logística', estado: 'abierto', estadoDb: 'recibido', fdeId: null, hitos: [], mensajes: [] }),
    trabajo('d5e6f7a8-4', 'Inventario de repuestos', { estado: 'cerrado', estadoDb: 'terminado' }),
  ];
  const avisos: any[] = vacio ? [] : [
    { id: 'v1', tipo: 'reparaciones', trabajoId: 'b7c8d9e0-2', trabajoNombre: 'Citas', cliente: 'Clínica Santa Ana', titulo: 'La prueba de recordatorios sigue fallando', detalle: 'El envío se corta cuando hay más de 50 citas.', cuando: 'hace 12 min', leido: false, resuelto: caso !== 'normal', resolucion: 'Reintentado', acciones: [{ id: 'reintentar', etiqueta: 'Dar otro intento', primaria: true, resultado: 'Reintentado' }, { id: 'ver', etiqueta: 'Ver trabajo', resultado: 'Visto' }] },
    { id: 'v2', tipo: 'aprobacion', trabajoId: 'a1b2c3d4-1', trabajoNombre: 'Pedidos', cliente: 'Panadería El Trigo', titulo: 'Aprobaron el hito 2', detalle: '', cuando: 'ayer', leido: true, resuelto: true, resolucion: 'Visto', acciones: [] },
  ];
  configurarServicios({
    listarTrabajos: async () => caso === 'error' ? fallar() : lista,
    obtenerPerfilFde: async () => vacio ? null : ({ id: 'f', nombre: 'Jared', iniciales: 'J', verificado: true, especialidad: 'Automatización', pais: 'Costa Rica', idiomas: ['es'], puntuacion: 4.6, nivel: 'Oro',
      senales: [['Entregas a tiempo', '96 %'], ['Respuesta', '2 h'], ['Clientes que vuelven', '3 de 4']].map(([etiqueta, valor]) => ({ etiqueta, valor, porcentaje: 90 })), recientes: [{ titulo: 'Inventario de repuestos', sector: 'Comercio', estrellas: 5 }] }),
    listarAvisos: async () => caso === 'error' ? fallar() : avisos,
    listarDispositivos: async () => vacio ? [] : [{ id: 'd1', nombre: 'Mac mini', sistema: 'mac', enLinea: true, detalle: 'Activa ahora.' }, { id: 'd2', nombre: 'PC de la casa', sistema: 'windows', enLinea: false, detalle: 'Activa ayer.' }],
    resolverAviso: async (id: string) => ({ ...avisos.find(a => a.id === id), resuelto: true, resolucion: 'Reintentado' }),
    crearTrabajo: async (e: any) => trabajo('nuevo-1', e.titulo ?? e.cliente, { hitos: [], mensajes: [], estado: 'abierto', estadoDb: 'recibido' }),
    renombrarTrabajo: async (id: string, titulo: string) => ({ ...lista.find(t => t.id === id), titulo }),
    aceptarTrabajo: async (id: string) => ({ ...lista.find(t => t.id === id), estado: 'en_curso', estadoDb: 'aceptado' }),
    enviarInstruccionTrabajo: async (_: string, texto: string) => ({ id: crypto.randomUUID(), quien: 'fde', hora: 'ahora', texto }),
  } as any);
  configurarServicioAuthEscritorio({
    urlMovil: 'https://ejemplo.test/movil', listarDispositivos: async () => vacio ? [] : [{ id: 'm1', nombre: 'Android de prueba', vinculado: '2026-12-21T12:00:00Z' }],
    guardarCodigo: async () => {}, consultarCodigoUsado: async () => false, eliminarDispositivo: async () => {},
  } as any);
}

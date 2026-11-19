import { avisosIniciales } from '$lib/datos/avisos';
import { casos } from '$lib/datos/casos';
import { dispositivos as dispositivosIniciales } from '$lib/datos/dispositivos';
import { propuestaFarmacia } from '$lib/datos/propuesta';
import { proyectosIniciales } from '$lib/datos/proyectos';
import { reuniones } from '$lib/datos/reuniones';
import { perfilFdeInicial, trabajosIniciales } from '$lib/datos/trabajos';
import { transcripcion } from '$lib/datos/transcripciones';
import type { CodigoVinculacion, Dispositivo, MensajeTrabajo, NuevoTrabajoEntrada, Trabajo } from '$lib/tipos';
import type { Servicios } from './tipos';
import { UMBRAL_CASO } from './tipos';

const normalizar = (s: string) => s.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '');
const VACIAS = new Set(['para', 'como', 'esta', 'esto', 'tiene', 'cliente', 'desde', 'entre', 'sobre']);
const copia = <T>(v: T): T => structuredClone(v);

let trabajosEnMemoria = copia(trabajosIniciales);
let avisosEnMemoria = copia(avisosIniciales);
let dispositivosEnMemoria = copia(dispositivosIniciales);
let codigoActivo: CodigoVinculacion | null = null;
let secuencia = 1;

/** Restablece los trabajos de ejemplo en memoria (útil para pruebas). */
export function reiniciarTrabajosEjemplo() {
  trabajosEnMemoria = copia(trabajosIniciales);
}

/** Restablece los avisos de ejemplo en memoria (útil para pruebas). */
export function reiniciarAvisosEjemplo() {
  avisosEnMemoria = copia(avisosIniciales);
}

/** Restablece los dispositivos y códigos de vinculación en memoria (útil para pruebas). */
export function reiniciarDispositivosEjemplo() {
  dispositivosEnMemoria = copia(dispositivosIniciales);
  codigoActivo = null;
}

function horaActual(): string {
  const ahora = new Date();
  return `${String(ahora.getHours()).padStart(2, '0')}:${String(ahora.getMinutes()).padStart(2, '0')}`;
}

function generarCodigoCorto(): string {
  const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
  let bloqueA = '';
  let bloqueB = '';
  for (let i = 0; i < 3; i++) {
    bloqueA += chars[(Math.floor(Math.random() * chars.length) + secuencia + i) % chars.length];
    bloqueB += chars[(Math.floor(Math.random() * chars.length) + secuencia * 3 + i) % chars.length];
  }
  secuencia++;
  return `CASTOR-${bloqueA}-${bloqueB}`;
}

/** Implementación en memoria para el prototipo. */
export const serviciosEjemplo: Servicios = {
  async listarDispositivos() {
    return copia(dispositivosEnMemoria);
  },
  async listarProyectos() {
    return copia(proyectosIniciales);
  },
  async propuestaPendiente() {
    return copia(propuestaFarmacia);
  },
  async listarReuniones() {
    return copia(reuniones);
  },
  async obtenerTranscripcion() {
    return copia(transcripcion);
  },
  async recientesCastor() {
    return copia(casos);
  },
  async aceptarSesion(id: string) {
    const p = propuestaFarmacia.proyecto;
    if (p && (p.id === id || id === 'farmacia' || p.sesion_id === id)) {
      if (!proyectosIniciales.some((x) => x.id === p.id)) {
        proyectosIniciales.unshift(structuredClone(p));
      }
    }
    return { id, estado: 'aceptada' };
  },
  async buscarCasos(consulta) {
    // Simula la búsqueda semántica: coincidencia por palabras + umbral
    const palabras = normalizar(consulta).split(/\s+/).filter((w) => w.length > 3 && !VACIAS.has(w));
    if (!palabras.length) return [];
    return copia(casos.filter((c) => c.sim >= UMBRAL_CASO && palabras.some((w) => normalizar(c.k).includes(w))));
  },
  async listarTrabajos() {
    return copia(trabajosEnMemoria);
  },
  async obtenerPerfilFde() {
    return copia(perfilFdeInicial);
  },
  async aceptarTrabajo(id: string) {
    const trabajo = trabajosEnMemoria.find((t) => t.id === id);
    if (!trabajo) throw new Error(`Trabajo no encontrado: ${id}`);
    trabajo.estado = 'en_curso';
    trabajo.esperandoFde = false;
    trabajo.etapaActual = 'En curso en el escritorio';
    trabajo.ultimoEvento = `Trabajo aceptado · ${horaActual()}`;
    return copia(trabajo);
  },
  async crearTrabajo(entrada: NuevoTrabajoEntrada): Promise<Trabajo> {
    const cliente = entrada.cliente.trim();
    if (!cliente) throw new Error('Escribe el nombre del cliente.');
    const titulo = entrada.titulo?.trim() || `Proyecto para ${cliente}`;
    const id = `trabajo-${Date.now()}-${secuencia++}`;
    const nuevo: Trabajo = {
      id,
      titulo,
      sector: entrada.sector ?? 'Comercio',
      publicado: 'Ahora mismo',
      encaje: 90,
      resumenCorto: `Trabajo creado desde el celular para ${cliente}. El escritorio preparará el espacio inicial.`,
      resumenCompleto: `Trabajo creado desde el control remoto móvil para ${cliente}, asignado a ${entrada.responsable}.`,
      requisitos: 5,
      requisitosCumplidos: 0,
      porAclarar: 1,
      contradicciones: ['Confirmar alcance inicial con el cliente'],
      fueraDeAlcance: [],
      presupuestoMin: 600,
      presupuestoMax: 1000,
      estado: 'en_curso',
      fijado: true,
      esperandoFde: false,
      etapaActual: 'Recién creado',
      responsable: entrada.responsable,
      reparacionesUsadas: 0,
      ultimoEvento: `Creado desde el celular · ${horaActual()}`,
      empresario: { nombre: cliente, calificacion: 4.8, trabajos: 1 },
      hitos: [
        { id: `${id}-h1`, numero: 1, titulo: 'Levantamiento inicial', monto: 300, estado: 'pendiente' },
        { id: `${id}-h2`, numero: 2, titulo: 'Entrega y validación', monto: 500, estado: 'pendiente' },
      ],
      mensajes: [
        {
          id: `${id}-m1`,
          quien: 'sistema',
          hora: horaActual(),
          texto: `Trabajo enviado al escritorio para ${cliente} (${entrada.responsable}).`,
        },
      ],
    };
    trabajosEnMemoria.unshift(nuevo);
    return copia(nuevo);
  },
  async enviarInstruccionTrabajo(id: string, texto: string, origen: 'texto' | 'voz'): Promise<MensajeTrabajo> {
    const trabajo = trabajosEnMemoria.find((t) => t.id === id);
    if (!trabajo) throw new Error(`Trabajo no encontrado: ${id}`);
    const limpio = texto.trim();
    if (!limpio) throw new Error('Escribe o dicta una instrucción antes de enviar.');
    const msg: MensajeTrabajo = {
      id: `msg-${Date.now()}-${secuencia++}`,
      quien: 'fde',
      autor: origen === 'voz' ? 'Ana Mora (dictado)' : 'Ana Mora',
      hora: horaActual(),
      texto: limpio,
    };
    trabajo.mensajes.push(msg);
    trabajo.ultimoEvento = `Instrucción enviada al escritorio · ${msg.hora}`;
    return copia(msg);
  },
  async listarAvisos() {
    return copia(avisosEnMemoria);
  },
  async resolverAviso(avisoId: string, accionId: string) {
    const aviso = avisosEnMemoria.find((a) => a.id === avisoId);
    if (!aviso) throw new Error(`Aviso no encontrado: ${avisoId}`);
    const accion = aviso.acciones.find((ac) => ac.id === accionId);
    if (!accion) throw new Error(`Acción no válida: ${accionId}`);
    aviso.leido = true;
    aviso.resuelto = true;
    aviso.resolucion = accion.resultado;

    // Refleja la decisión en el trabajo asociado
    const trabajo = trabajosEnMemoria.find((t) => t.id === aviso.trabajoId);
    if (trabajo) {
      if (aviso.tipo === 'reparaciones' && accionId === 'reintentar') {
        trabajo.reparacionesUsadas = 0;
        trabajo.esperandoFde = false;
        trabajo.ultimoEvento = 'Reintento automático enviado al escritorio';
      } else if (aviso.tipo === 'reparaciones' && accionId === 'revisar') {
        trabajo.esperandoFde = false;
        trabajo.etapaActual = 'En revisión por FDE';
        trabajo.ultimoEvento = 'Tomado por el FDE para revisión directa';
      } else if (aviso.tipo === 'aprobacion' && accionId === 'aceptar') {
        trabajo.estado = 'en_curso';
        trabajo.esperandoFde = false;
        trabajo.etapaActual = 'En curso en el escritorio';
        trabajo.ultimoEvento = 'Iniciado tras aprobación del cliente';
      }
      trabajo.mensajes.push({
        id: `sys-${Date.now()}-${secuencia++}`,
        quien: 'sistema',
        hora: horaActual(),
        texto: accion.resultado,
      });
    }
    return copia(aviso);
  },
  async generarCodigoVinculacion() {
    const codigo = generarCodigoCorto();
    codigoActivo = {
      codigo,
      cargaQr: `castor://vincular/${codigo}`,
      expiraEnSeg: 120,
      creadoEn: Date.now(),
    };
    return copia(codigoActivo);
  },
  async vincularDispositivo(codigo: string, nombre?: string): Promise<Dispositivo> {
    const limpio = codigo.trim().toUpperCase();
    if (!limpio) throw new Error('El código de vinculación está vacío.');
    if (codigoActivo && codigoActivo.codigo !== limpio) {
      throw new Error('Código inválido o vencido. Genera un código nuevo.');
    }
    const nuevo: Dispositivo = {
      id: `movil-${Date.now()}-${secuencia++}`,
      nombre: nombre?.trim() || 'Celular de Ana',
      sistema: 'movil',
      detalle: 'Control remoto · vinculado con QR',
      enLinea: true,
    };
    dispositivosEnMemoria.push(nuevo);
    codigoActivo = null;
    return copia(nuevo);
  },
  async desvincularDispositivo(id: string) {
    const idx = dispositivosEnMemoria.findIndex((d) => d.id === id);
    if (idx === -1) throw new Error(`Dispositivo no encontrado: ${id}`);
    if (dispositivosEnMemoria[idx].actual) {
      throw new Error('No puedes desvincular el equipo desde donde estás trabajando.');
    }
    dispositivosEnMemoria.splice(idx, 1);
  },
};

export type Disparador =
  | { tipo: 'manual' }
  | { tipo: 'intervalo'; minutos: number }
  | { tipo: 'carpeta'; carpeta: string; extension: string | null; subcarpetas: boolean }
  | { tipo: 'fase'; proyecto_id: string }
  | { tipo: 'diario'; hora: string }
  | { tipo: 'semanal'; dias: number[]; hora: string };
export type Operador = 'igual' | 'distinto' | 'contiene' | 'no_contiene' | 'vacio' | 'no_vacio' | 'mayor' | 'menor';
export type Regla = { valor: string; operador: Operador; comparar: string };
export type Paso = {
  id?: string; nombre?: string | null; tipo: string;
  agente?: 'codex'; cuenta?: string | null; instruccion?: string; carpeta?: string;
  titulo?: string | null; contenido?: string; reemplazar?: boolean;
  reglas?: Regla[]; union?: 'todas' | 'alguna'; si?: Paso[]; no?: Paso[];
  lista?: string; tope?: number; pasos?: Paso[];
  reintentos?: number; espera_segundos?: number; si_falla?: 'detener' | 'seguir';
};
export type PasoAgente = Paso & { tipo: 'agente'; agente: 'codex'; cuenta: string | null; instruccion: string; carpeta: string };
export type PasoCondicion = Paso & { tipo: 'condicion'; reglas: Regla[]; si: Paso[]; no: Paso[] };
export type PasoRepetir = Paso & { tipo: 'repetir'; lista: string; pasos: Paso[] };
import { validarPasos, normalizarPasos } from './control';
export type Salida = { aviso: boolean; chat_proyecto: boolean };
export type Automatizacion = {
  id: string; proyecto_id: string; nombre: string; disparador: Disparador;
  pasos: Paso[]; salida: Salida; pausada: boolean; creada: number; proxima: number | null;
};
export type EntradaAutomatizacion = Omit<Automatizacion, 'creada' | 'proxima' | 'id'> & { id: string | null };
export type Corrida = {
  id: string; automatizacion_id: string; proyecto_id: string; inicio: number; fin: number | null;
  estado: 'corriendo' | 'lista' | 'error' | 'cancelada' | 'lista_con_avisos' | 'omitida' | 'espera_aprobacion' | 'rechazada' | 'ejecutando';
  motivo: 'horario' | 'manual' | 'atrasada' | 'disparador';
  pasos?: RegistroPaso[]; disparador?: unknown; prueba?: boolean;
  solicitud?: Solicitud | null; revision?: number;
  resumen: string | null; error: string | null;
};
export type Solicitud = { id: string; automatizacion_id: string; corrida_id: string; ruta: string; fecha: number; huella: string;
  accion: ArchivoResuelto };
export type ArchivoResuelto = { destino: string; contenido: string; anterior: string | null; huella_anterior: string | null };
export type RegistroPaso = {
  id: string; nombre: string | null; estado: Corrida['estado']; inicio: number; fin: number | null;
  ruta?: string; intento?: number; reintentos?: number;
  entrada: string; salida: string | null; salida_json: unknown; error: string | null;
};
export type Cambio = { automatizacion_id: string; corrida: Corrida };

export const diasSemana = ['lunes', 'martes', 'miércoles', 'jueves', 'viernes', 'sábado', 'domingo'];
export const nombresEstado: Record<Corrida['estado'], string> = {
  corriendo: 'En curso', lista: 'Lista', error: 'Error', cancelada: 'Cancelada', lista_con_avisos: 'Lista con avisos', omitida: 'Omitida', espera_aprobacion: 'Espera tu aprobación', rechazada: 'Rechazada', ejecutando: 'Escribiendo',
};
export const nombresMotivo: Record<Corrida['motivo'], string> = {
  disparador: 'Por un cambio', horario: 'Programada', manual: 'Manual', atrasada: 'Atrasada: la app estaba cerrada',
};

export function validar(entrada: EntradaAutomatizacion): string | null {
  if (!entrada.proyecto_id) return 'Elige un proyecto.';
  const fueraDeLimite = (texto: string, maximo: number) => !texto.trim() || [...texto].length > maximo;
  if (fueraDeLimite(entrada.nombre, 120)) return 'Escribe un nombre de 1 a 120 caracteres.';
  const d = entrada.disparador;
  if ((d.tipo === 'diario' || d.tipo === 'semanal') && !/^([01]\d|2[0-3]):[0-5]\d$/.test(d.hora)) return 'Indica una hora válida (HH:MM).';
  if (d.tipo === 'semanal' && (!d.dias.length || new Set(d.dias).size !== d.dias.length ||
    d.dias.some(dia => !Number.isInteger(dia) || dia < 1 || dia > 7))) return 'Elige entre uno y siete días distintos.';
  if (d.tipo === 'intervalo' && (!Number.isInteger(d.minutos) || d.minutos < 5 || d.minutos > 525600)) return 'Indicá un intervalo de 5 minutos a un año.';
  if (d.tipo === 'carpeta') {
    if (!d.carpeta.startsWith('/')) return 'Elegí una carpeta con ruta absoluta.';
    if (d.extension && !/^[a-z0-9]{1,32}$/i.test(d.extension)) return 'Escribí la extensión sin punto, solo con letras y números.';
  }
  if (d.tipo === 'fase' && !d.proyecto_id) return 'Elegí el proyecto de la fase.';
  return validarPasos(entrada.pasos);
}

const enumerar = new Intl.ListFormat('es-CR');
export function textoDisparador(d: Disparador): string {
  switch (d.tipo) {
    case 'intervalo': return d.minutos % 60 === 0 ? `Cada ${d.minutos / 60} horas` : `Cada ${d.minutos} minutos`;
    case 'carpeta': return `Cambios en ${d.carpeta}`;
    case 'fase': return 'Al terminar una fase';
    case 'manual': return 'Solo manual';
    case 'diario': return `Cada día a las ${d.hora}`;
    case 'semanal': return `Cada ${enumerar.format([...d.dias].sort((a, b) => a - b).map(dia => diasSemana[dia - 1]))} a las ${d.hora}`;
  }
}

export function fechaLocal(ms: number, incluirAnio = false): string {
  return new Date(ms).toLocaleString('es-CR', {
    weekday: 'long', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit', hourCycle: 'h23',
    year: incluirAnio ? 'numeric' : undefined,
  }).replace(/^(\p{L}+), /u, '$1 ');
}

export function textoProxima(a: Automatizacion): string {
  if (a.pausada) return 'Pausada';
  return a.proxima === null ? 'Sin próxima ejecución' : `Próxima: ${fechaLocal(a.proxima)}`;
}

export function duracion(inicio: number, fin: number): string {
  const segundos = Math.floor(Math.max(0, fin - inicio) / 1000);
  if (segundos < 60) return `${segundos} s`;
  return `${Math.floor(segundos / 60)} min ${segundos % 60} s`;
}

export function nuevoPaso(cuenta: string | null): PasoAgente {
  return { id: crypto.randomUUID(), nombre: null, tipo: 'agente', agente: 'codex', cuenta, instruccion: '', carpeta: '' };
}

export function nuevaEntrada(proyecto_id: string, cuenta: string | null, plantilla = false): EntradaAutomatizacion {
  const paso = nuevoPaso(cuenta);
  if (plantilla) paso.instruccion = 'Lee todas las facturas de la carpeta y entrégame un resumen: total por proveedor y por moneda, facturas vencidas o por vencer y cualquier dato raro.';
  return {
    id: null, proyecto_id, nombre: plantilla ? 'Resumen semanal de facturas' : '',
    disparador: plantilla ? { tipo: 'semanal', dias: [1], hora: '08:00' } : { tipo: 'manual' },
    pasos: [paso], salida: { aviso: false, chat_proyecto: false }, pausada: false,
  };
}

export function editarEntrada(a: Automatizacion): EntradaAutomatizacion {
  return {
    id: a.id, proyecto_id: a.proyecto_id, nombre: a.nombre, pausada: a.pausada,
    disparador: a.disparador.tipo === 'semanal' ? { ...a.disparador, dias: [...a.disparador.dias] } : { ...a.disparador },
    pasos: normalizarPasos(a.pasos), salida: { ...a.salida },
  };
}

export function textoRuta(ruta: string): string {
  return ruta.split('/').filter(Boolean).map((parte, i) => {
    if (i % 2 === 0) return parte;
    if (parte === 'si') return 'Si se cumple';
    if (parte === 'no') return 'Si no se cumple';
    return /^\d+$/.test(parte) ? `Vuelta ${parte}` : parte;
  }).join(' / ');
}

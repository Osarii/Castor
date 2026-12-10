import type { ObjetivoPersistente, TareaObjetivo } from './contrato';
import type { RespuestaActividadCorrida } from '$lib/servicios/vistaFases';

export function estresPintadoActivo() {
  return typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__ &&
    typeof window !== 'undefined' && window.__QUIMERA_ESTRES_PINTADO__ === true;
}

export const idProyectoEstres = 'prueba-pintado';
const misionEstres = 'prueba-pintado-fase';
const inicio = Date.now() - 10_000;
const avisos = [
  'Prueba de pintado: la fase sigue en curso.',
  'Prueba de pintado: se está registrando la actividad.',
];
const fase: TareaObjetivo = {
  id: 'fase-1', criterio: 'Preparar el proyecto de prueba', estado: 'verificada', intentos: 1,
  intentos_agente: 1, intentos_totales: 1, depende_de: [], revision_manual: false,
  archivos_aceptacion: [], agentes: ['claude'], motivo: '',
};
const objetivo: ObjetivoPersistente = {
  id: 'prueba-pintado-objetivo', titulo: 'Fase en curso · Prueba de pintado', estado: 'en_curso',
  politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
  creado_en: new Date(inicio).toISOString(), pausado: false, cancelado: false, vencido: false,
  invocaciones_reservadas: 1, revision_plan: 1, avisos,
  tareas: [fase, { ...fase, id: 'fase-2', depende_de: [fase.id], criterio: 'Mantener visible la actividad',
    estado: 'en_curso', mision: misionEstres }],
};

export function objetivosEstres(evento: number): ObjetivoPersistente[] {
  return [{
    ...objetivo,
    avisos: [...avisos, `Evento simulado ${evento}`],
    tareas: [fase, { ...objetivo.tareas[1], motivo: `Actividad de prueba ${evento}` }],
  }];
}

export function actividadEstres(mision: string, desde: number, resumen = false): RespuestaActividadCorrida | undefined {
  if (mision !== misionEstres || !estresPintadoActivo()) return;
  const ahora = Date.now();
  // Un lote acotado durante el ensayo deja la fase activa sin acumular datos indefinidamente.
  const total = Math.min(450, Math.floor((ahora - inicio) / 400));
  const primero = Math.min(total, resumen ? Math.max(0, total - 1) : desde);
  return {
    total,
    pasos: Array.from({ length: total - primero }, (_, i) => {
      const n = primero + i;
      return {
        id: `prueba-paso-${n}`, tipo: 'edicion', titulo: 'Cambio de prueba',
        ruta: 'prueba.txt', cuerpo_tipo: 'diff', cuerpo: '@@ -1 +1 @@\n-Antes\n+Prueba de pintado',
        ts: inicio + n * 400, fallo: false, en_curso: false,
      };
    }),
    paso_vivo: { tipo: 'agente', inicio_ms: inicio, agente: 'claude', rol: 'implementador' },
    ultimo_evento_ms: inicio + total * 400,
  };
}

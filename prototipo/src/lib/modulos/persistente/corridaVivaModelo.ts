import type { PasoVivoCorrida, RespuestaActividadCorrida } from '$lib/servicios/vistaFases';
import { nombreProveedor } from './resumenFases';
import { leerAgenteTraza, rolAgenteTraza, type AgenteTraza } from './trazaAgente';

export type CorridaViva = Pick<RespuestaActividadCorrida, 'paso_vivo' | 'ultimo_evento_ms'>;

const etapas: Record<string, string> = {
  copia: 'Preparando la copia de trabajo',
  dependencias: 'Instalando las dependencias',
  preparacion: 'Preparando el entorno de la fase',
  captura_antes: 'Tomando la captura inicial',
  evidencia_antes: 'Recopilando la evidencia inicial',
  pruebas: 'Probando',
  destrabador: 'Diagnosticando el bloqueo de la fase',
};
const acciones: Record<NonNullable<AgenteTraza['rol']>, string> = {
  supervisor: 'está preparando el plan', implementador: 'está implementando', auditor: 'está revisando los cambios',
  destrabador: 'está diagnosticando el bloqueo',
  redactor: 'está redactando la consigna', ejecutor: 'está ejecutando la fase',
  verificador: 'está verificando el resultado', planificador: 'está preparando el plan',
};

export function etiquetaEtapaViva(tipo: string) {
  return Object.hasOwn(etapas, tipo) ? etapas[tipo] : undefined;
}

export function agenteDelPaso(paso: PasoVivoCorrida | null | undefined): AgenteTraza | undefined {
  if (!paso?.agente) return;
  return leerAgenteTraza(`${paso.agente} · ${paso.rol ?? ''}`)
    ?? { nombre: nombreProveedor(paso.agente), rol: rolAgenteTraza(paso.rol) };
}

export function tiempoVivo(ms: number) {
  const segundos = Math.floor(Math.max(0, ms) / 1000);
  return `${Math.floor(segundos / 60)}:${String(segundos % 60).padStart(2, '0')}`;
}

export function presentarCorridaViva(corrida: CorridaViva | undefined, ahora: number) {
  const paso = corrida?.paso_vivo;
  const agente = agenteDelPaso(paso);
  const rol = agente?.rol;
  const ultimo = Math.max(paso?.inicio_ms ?? 0, corrida?.ultimo_evento_ms ?? 0);
  return {
    mensaje: agente ? `${agente.nombre} ${rol ? acciones[rol] : 'está trabajando'}`
      : (paso && etiquetaEtapaViva(paso.tipo)) ?? 'Sin paso activo informado por el motor',
    tiempo: paso ? tiempoVivo(ahora - paso.inicio_ms) : undefined,
    silencio: ultimo > 0 && ahora - ultimo >= 90_000 ? tiempoVivo(ahora - ultimo) : undefined,
  };
}

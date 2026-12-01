import { cerebro } from '$lib/servicios/cerebro';
import type { ConfigCupos, EstadoCupos, CuentaCupos } from './cupos';
import type { Proveedor } from '../cuotas/modelo';
export function estadoCupos() { return cerebro<EstadoCupos>('cupos_estado', {}); }
export function guardarCupos(config: ConfigCupos) { return cerebro<EstadoCupos>('cupos_guardar', { config }); }
export function cuentaCupos(proveedor: Proveedor, cuenta: string, consultar = false) {
  return cerebro<CuentaCupos>(consultar ? 'cupos_consultar' : 'cupos_cuenta', { proveedor, cuenta });
}
export function confirmarCupo(clave: string) { return cerebro<EstadoCupos>('cupos_confirmar', { clave, confirmado: true }); }
import { aprobacionVeredicto, type Veredicto } from './veredicto';
export function analizarVeredicto(id: string, tarea: string) { return cerebro<Veredicto>('veredicto_analizar', { id, tarea }); }
export function integrarVeredicto(id: string, tarea: string, informe: Veredicto, aceptarRompe: boolean) {
  return cerebro('veredicto_integrar', { id, tarea, ...aprobacionVeredicto(informe, aceptarRompe) });
}
import type { Memoria } from './modelo';
import type { Pregunta } from './preguntas';
import type { Directorio } from './directorio';
import type { EstadoImpacto, InformeImpacto } from './impacto';
import type { EstadoSeguridad, InformeSeguridad } from './seguridad';
export function estadoSeguridad(repo: string) { return cerebro<EstadoSeguridad>('seguridad_estado', { repo }); }
export function activarSeguridad(repo: string, activo: boolean) { return cerebro<EstadoSeguridad>(activo ? 'seguridad_activar' : 'seguridad_desactivar', { repo }); }
export function analizarSeguridad(repo: string, consultar: boolean) { return cerebro<InformeSeguridad>(consultar ? 'seguridad_consultar' : 'seguridad_analizar', { repo }); }
export function estadoImpacto(repo: string) { return cerebro<EstadoImpacto>('impacto_estado', { repo }); }
export function activarImpacto(repo: string, activo: boolean) { return cerebro<EstadoImpacto>(activo ? 'impacto_activar' : 'impacto_desactivar', { repo }); }
export function analizarImpacto(repo: string) { return cerebro<InformeImpacto>('impacto_analizar', { repo }); }
export function estadoDirectorio(repo: string) { return cerebro<Directorio>('directorio_estado', { repo }); }
export function calcularDirectorio(repo: string) { return cerebro<Directorio>('directorio_calcular', { repo }); }
export function desactivarDirectorio(repo: string) { return cerebro<Directorio>('directorio_desactivar', { repo }); }
export function cargar(repo: string) { return cerebro<Memoria>('listar', { repo }); }
export function activar(repo: string, activo: boolean) { return cerebro<Memoria>('activar', { repo, activo }); }
export function borrar(repo: string, id: string) { return cerebro<Memoria>('borrar', { repo, id }); }
export function preguntas(repo: string) { return cerebro<Pregunta[]>('preguntas', { repo }); }
export function responder(repo: string, p: Pregunta, respuesta: string) {
  return cerebro<null>('responder', { repo, objetivo: p.objetivo, tarea: p.tarea, mision: p.mision, respuesta });
}
export function cancelarPregunta(repo: string, p: Pregunta) {
  return cerebro<null>('cancelar_pregunta', { repo, objetivo: p.objetivo, tarea: p.tarea, mision: p.mision });
}

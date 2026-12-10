import type { ModoObjetivo, EstadoObjetivo, EstadoTarea, NuevoObjetivoInput, TareaObjetivo, ObjetivoPersistente } from './contrato';
import { AGENTES, esAgenteValido, esRevisorValido, validarConfigModelo } from '$lib/util/rolesAgentes';
import { idCuentaCodexValido } from '$lib/util/cuentas';

// -------------------------------------------------------------
// Validaciones puras en cliente (probadas con bun test)
// -------------------------------------------------------------

const REGEX_UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;
const REGEX_ID_TAREA = /^[a-zA-Z0-9_-]{1,64}$/;
const REGEX_SHA1 = /^[0-9a-fA-F]{40}$/;
const AGENTES_IMPLEMENTADORES_VALIDOS: readonly string[] = AGENTES;

/**
 * Valida un SHA-1 de Git (40 caracteres hexadecimales).
 */
export function validarShaGit(sha: string): boolean {
  return REGEX_SHA1.test(sha.trim());
}

/**
 * Detecta si existe algún ciclo de dependencias en una lista de tareas usando el algoritmo de Kahn.
 */
export function detectarCicloDependencias(
  tareas: Array<{ id: string; depende_de?: string[] }>,
): { hayCiclo: boolean; error?: string } {
  const inDegree = new Map<string, number>();
  const adj = new Map<string, string[]>();

  for (const t of tareas) {
    inDegree.set(t.id, 0);
    adj.set(t.id, []);
  }

  for (const t of tareas) {
    const deps = t.depende_de || [];
    for (const dep of deps) {
      if (!inDegree.has(dep)) {
        return { hayCiclo: true, error: `La tarea '${t.id}' depende de '${dep}' que no existe en el objetivo` };
      }
      if (dep === t.id) {
        return { hayCiclo: true, error: `La tarea '${t.id}' no puede depender de sí misma` };
      }
      adj.get(dep)?.push(t.id);
      inDegree.set(t.id, (inDegree.get(t.id) ?? 0) + 1);
    }
  }

  const cola: string[] = [];
  for (const [id, grado] of inDegree.entries()) {
    if (grado === 0) {
      cola.push(id);
    }
  }

  let visitados = 0;
  while (cola.length > 0) {
    const actual = cola.shift()!;
    visitados += 1;
    const vecinos = adj.get(actual) || [];
    for (const v of vecinos) {
      const nuevoGrado = (inDegree.get(v) ?? 1) - 1;
      inDegree.set(v, nuevoGrado);
      if (nuevoGrado === 0) {
        cola.push(v);
      }
    }
  }

  if (visitados < tareas.length) {
    return { hayCiclo: true, error: 'Se detectó una dependencia circular entre las tareas del objetivo' };
  }

  return { hayCiclo: false };
}

/**
 * Valida un manifiesto de misión conforme al schema S0 (orchestor.mission/v1).
 */
export function validarManifiestoMision(manifiesto: unknown): { ok: boolean; error?: string } {
  if (!manifiesto || typeof manifiesto !== 'object') {
    return { ok: false, error: 'El manifiesto debe ser un objeto JSON válido' };
  }
  const m = manifiesto as Record<string, unknown>;

  if (m.schema !== 'orchestor.mission/v1') {
    return { ok: false, error: "El esquema del manifiesto debe ser 'orchestor.mission/v1'" };
  }

  if (!m.project || typeof m.project !== 'object') {
    return { ok: false, error: 'Falta la sección project en el manifiesto' };
  }
  const p = m.project as Record<string, unknown>;
  if (!p.id || typeof p.id !== 'string') {
    return { ok: false, error: 'Falta project.id en el manifiesto' };
  }
  if (!p.repo || typeof p.repo !== 'string') {
    return { ok: false, error: 'Falta project.repo en el manifiesto' };
  }
  if (!p.base_commit || typeof p.base_commit !== 'string') {
    return { ok: false, error: 'Falta project.base_commit en el manifiesto' };
  }

  if (!m.objective || typeof m.objective !== 'string') {
    return { ok: false, error: 'Falta el campo objective en el manifiesto' };
  }
  if (m.objective.length > 1200) {
    return { ok: false, error: 'El objective del manifiesto excede 1200 caracteres' };
  }

  if (!Array.isArray(m.authorized_files)) {
    return { ok: false, error: 'authorized_files debe ser un arreglo' };
  }

  if (!Array.isArray(m.assignments) || m.assignments.length === 0) {
    return { ok: false, error: 'assignments debe ser un arreglo con al menos una asignación' };
  }

  for (const a of m.assignments) {
    if (!a || typeof a !== 'object') {
      return { ok: false, error: 'Asignación inválida en manifiesto' };
    }
    const asign = a as Record<string, unknown>;
    if (!asign.agent || typeof asign.agent !== 'string' || !esAgenteValido(asign.agent)) {
      return { ok: false, error: 'Agente inválido en asignación del manifiesto' };
    }
    if (!Array.isArray(asign.write_scope)) {
      return { ok: false, error: 'write_scope en asignación debe ser un arreglo' };
    }
    const valCfg = validarConfigModelo(asign.config);
    if (!valCfg.ok) {
      return { ok: false, error: `Configuración inválida en asignación: ${valCfg.error}` };
    }
  }

  if (m.supervisor !== undefined && m.supervisor !== null && !esRevisorValido(m.supervisor)) {
    return { ok: false, error: `Supervisor no soportado '${String(m.supervisor)}'` };
  }
  if (m.auditor !== undefined && m.auditor !== null && !esRevisorValido(m.auditor)) {
    return { ok: false, error: `Auditor no soportado '${String(m.auditor)}'` };
  }
  for (const [nombre, cfg] of [
    ['supervisor', m.supervisor_config],
    ['auditor', m.auditor_config],
  ] as const) {
    const valCfg = validarConfigModelo(cfg);
    if (!valCfg.ok) {
      return { ok: false, error: `Configuración inválida en ${nombre}: ${valCfg.error}` };
    }
  }

  return { ok: true };
}

/**
 * Valida rigurosamente la solicitud de creación o previsualización de un objetivo persistente.
 */
export function validarNuevoObjetivo(nuevo: NuevoObjetivoInput): { ok: boolean; error?: string } {
  if (nuevo.cuenta_codex !== undefined && !idCuentaCodexValido(nuevo.cuenta_codex)) {
    return { ok: false, error: 'La cuenta de Codex no es válida. Elige una cuenta en el selector o usa la cuenta por defecto.' };
  }
  if (nuevo.cuenta_claude !== undefined && !idCuentaCodexValido(nuevo.cuenta_claude)) return { ok: false, error: 'El ID de cuenta Claude no es válido.' };
  if (nuevo.cuenta_agy !== undefined && !idCuentaCodexValido(nuevo.cuenta_agy)) return { ok: false, error: 'El ID de cuenta Gravity no es válido.' };
  if (!nuevo.solicitud_id || !REGEX_UUID.test(nuevo.solicitud_id.trim())) {
    return { ok: false, error: "El parámetro 'solicitud_id' debe ser un UUID válido" };
  }

  const titulo = (nuevo.titulo || '').trim();
  if (titulo.length < 1 || titulo.length > 200) {
    return { ok: false, error: 'El título del objetivo debe tener entre 1 y 200 caracteres' };
  }

  const pol = nuevo.politica;
  if (!pol) {
    return { ok: false, error: 'Falta la política del objetivo' };
  }
  if (pol.max_fases_por_corrida !== undefined && (!Number.isInteger(pol.max_fases_por_corrida) || pol.max_fases_por_corrida < 1)) {
    return { ok: false, error: 'El máximo de fases por corrida debe ser un entero mayor que cero' };
  }
  if (pol.concurrencia_maxima_fases !== undefined && (!Number.isInteger(pol.concurrencia_maxima_fases) || pol.concurrencia_maxima_fases < 1 || pol.concurrencia_maxima_fases > 4)) return { ok: false, error: 'La concurrencia máxima de fases debe ser un entero entre 1 y 4' };

  if (!['supervisado', 'semiautonomo', 'autonomo_controlado'].includes(pol.modo)) {
    return { ok: false, error: `Modo de política desconocido: '${pol.modo}'` };
  }

  if (pol.intentos_totales < 1) {
    return { ok: false, error: 'La política debe permitir al menos 1 intento total' };
  }
  if (pol.intentos_por_agente < 1 || pol.intentos_por_agente > pol.intentos_totales) {
    return {
      ok: false,
      error: 'Los intentos por agente deben ser mayores a 0 y no exceder los intentos totales',
    };
  }
  if (pol.estancamiento < 1) {
    return { ok: false, error: 'El umbral de estancamiento debe ser al menos 1' };
  }

  if (!Array.isArray(nuevo.tareas) || nuevo.tareas.length === 0 || nuevo.tareas.length > 50) {
    return { ok: false, error: 'El objetivo debe tener entre 1 y 50 tareas' };
  }

  const idsVistos = new Set<string>();

  for (const t of nuevo.tareas) {
    const tid = (t.id || '').trim();
    if (!REGEX_ID_TAREA.test(tid)) {
      return {
        ok: false,
        error: `El id de tarea '${tid}' es inválido (debe tener entre 1 y 64 caracteres alfanuméricos, guion o guion bajo)`,
      };
    }
    if (idsVistos.has(tid)) {
      return { ok: false, error: `Id de tarea duplicado: '${tid}'` };
    }
    idsVistos.add(tid);

    const criterio = (t.criterio || '').trim();
    if (criterio.length < 1 || criterio.length > 2000) {
      return {
        ok: false,
        error: `El criterio de la tarea '${tid}' debe tener entre 1 y 2000 caracteres`,
      };
    }

    if (!Array.isArray(t.variantes) || t.variantes.length === 0) {
      return { ok: false, error: `La tarea '${tid}' debe tener al menos una variante de agente` };
    }

    const archivosAceptacion = t.archivos_aceptacion || [];

    for (const v of t.variantes) {
      if (!AGENTES_IMPLEMENTADORES_VALIDOS.includes(v.agente)) {
        return {
          ok: false,
          error: `La tarea '${tid}' especifica un agente no soportado '${v.agente}' (solo 'claude', 'codex' y 'antigravity')`,
        };
      }
      const valMan = validarManifiestoMision(v.manifiesto);
      if (!valMan.ok) {
        return { ok: false, error: `Error en manifiesto de tarea '${tid}': ${valMan.error}` };
      }

      const man = v.manifiesto as {
        authorized_files: string[];
        assignments: Array<{ write_scope: string[] }>;
      };

      for (const arch of archivosAceptacion) {
        if (man.authorized_files.includes(arch)) {
          return {
            ok: false,
            error: `El archivo de aceptación '${arch}' no puede estar en el alcance de escritura (authorized_files) de la tarea '${tid}'`,
          };
        }
        for (const asign of man.assignments) {
          if (asign.write_scope?.includes(arch)) {
            return {
              ok: false,
              error: `El archivo de aceptación '${arch}' no puede estar en el write_scope de la tarea '${tid}'`,
            };
          }
        }
      }
    }
  }

  // Detección de ciclos
  const resCiclos = detectarCicloDependencias(nuevo.tareas);
  if (resCiclos.hayCiclo) {
    return { ok: false, error: resCiclos.error };
  }

  return { ok: true };
}

// -------------------------------------------------------------
// Etiquetas legibles y mapeos en español neutro
// -------------------------------------------------------------

export const ETIQUETAS_ESTADO_OBJETIVO: Record<EstadoObjetivo, string> = {
  pausado: 'En pausa',
  en_curso: 'En ejecución',
  esperando_operador: 'Requiere operador',
  verificado: 'Verificado',
  cancelado: 'Cancelado',
  bloqueado: 'Bloqueado',
};

export const ETIQUETAS_ESTADO_TAREA: Record<EstadoTarea, string> = {
  pendiente: 'Pendiente',
  esperando_aprobacion: 'Esperando aprobación',
  en_curso: 'En ejecución',
  verificada: 'Verificada (PASS)',
  fallida: 'Fallida',
  fallida_auditoria: 'Fallida por auditoría',
  auditoria_incompleta: 'Auditoría incompleta',
  descartada: 'Descartada',
  bloqueada: 'Bloqueada (Recuperación)',
  parcial: 'Parcial (cambios sin verificar)',
};

export const ETIQUETAS_MODO_OBJETIVO: Record<ModoObjetivo, string> = {
  supervisado: 'Supervisado (autorizar cada avance)',
  semiautonomo: 'Semiautónomo (pausa ante fallos)',
  autonomo_controlado: 'Autónomo controlado (reintentos automáticos)',
};

export function etiquetaEstadoObjetivo(estado: EstadoObjetivo | string): string {
  return ETIQUETAS_ESTADO_OBJETIVO[estado as EstadoObjetivo] || estado;
}

export function etiquetaEstadoTarea(estado: EstadoTarea | string): string {
  return ETIQUETAS_ESTADO_TAREA[estado as EstadoTarea] || estado;
}

export function etiquetaModo(modo: ModoObjetivo | string): string {
  return ETIQUETAS_MODO_OBJETIVO[modo as ModoObjetivo] || modo;
}

/**
 * Indica si el objetivo requiere atención directa y urgente del operador humano.
 */
export function requiereAtencionOperador(obj: ObjetivoPersistente): boolean {
  if (obj.estado === 'esperando_operador' || obj.estado === 'bloqueado') {
    return true;
  }
  return obj.tareas.some(
    (t) =>
      t.estado === 'esperando_aprobacion' ||
      t.estado === 'bloqueada' ||
      t.estado === 'auditoria_incompleta' ||
      (t.estado === 'pendiente' && t.revision_manual && t.intentos === 0),
  );
}

export function accionReanudarProyecto(
  objetivo: Pick<ObjetivoPersistente, 'id' | 'pausado' | 'cancelado' | 'vencido'>,
  continuar: (id: string, confirmado: true) => Promise<unknown>,
) {
  return objetivo.pausado && !objetivo.cancelado && !objetivo.vencido
    ? { texto: 'Reanudar proyecto', ejecutar: () => continuar(objetivo.id, true) }
    : null;
}

export function ejecucionAutomatica(objetivo: ObjetivoPersistente): boolean {
  return objetivo.politica.permisos != null || objetivo.tareas.some(t => t.plan_fase || /^fase-0*[1-9]\d*$/.test(t.id));
}

/**
 * Describe la siguiente acción recomendada o necesaria para una tarea.
 */
export function siguientePasoTarea(t: TareaObjetivo, limiteTotales: number, objetivo?: ObjetivoPersistente): string {
  if (objetivo && ejecucionAutomatica(objetivo) && t.estado === 'esperando_aprobacion') {
    return t.motivo;
  }
  if (objetivo && ejecucionAutomatica(objetivo) && t.estado === 'pendiente') {
    const espera = objetivo.tareas.findIndex(fase => t.depende_de.includes(fase.id)
      && (fase.estado !== 'verificada' || Boolean(fase.rama_fase && !fase.integrada_en)));
    return espera < 0 ? 'Lista para despacho automático en cuanto haya un agente disponible.'
      : `Esperando a la fase ${espera + 1}.`;
  }
  if (t.estado === 'bloqueada') {
    return 'Tarea bloqueada tras reinicio. Pause el objetivo y use la revisión de recuperación.';
  }
  if (t.estado === 'esperando_aprobacion') {
    if (t.intentos >= limiteTotales) {
      return 'Límite total de intentos alcanzado. Se requiere ajustar política o descartar tarea.';
    }
    if (t.motivo?.startsWith('BLOQUEO:')) {
      return 'Corrija la causa del bloqueo y use la revisión de recuperación antes de autorizar otro intento.';
    }
    if (t.diagnostico === 'pruebas') {
      return 'Revise las pruebas fallidas antes de autorizar el siguiente intento.';
    }
    if (t.diagnostico === 'auditoria') {
      return 'Revise los hallazgos de auditoría antes de autorizar el siguiente intento.';
    }
    return 'Esperando autorización explícita del operador para continuar.';
  }
  if (t.estado === 'pendiente') {
    if (t.depende_de?.length > 0 && t.intentos === 0 && !t.base_integrada) {
      return 'Requiere confirmar la base Git integrada que incluye las dependencias.';
    }
    if (t.revision_manual && t.intentos === 0) {
      return 'Revisión manual activa: autoriza el primer intento cuando esté listo.';
    }
    return 'Lista para despacho automático en cuanto haya un agente disponible.';
  }
  if (t.estado === 'verificada') {
    return 'Completada y verificada con pruebas y auditoría PASS.';
  }
  if (t.estado === 'descartada') {
    return 'Descartada por el operador. Su historial se conserva.';
  }
  if (t.estado === 'auditoria_incompleta') return 'Implementación terminada y pruebas OK. Vuelve a auditar el candidato.';
  if (t.estado === 'fallida_auditoria') return 'El auditor rechazó el candidato. Revisa los hallazgos en la evidencia.';
  if (t.estado === 'fallida') {
    return 'Intentos agotados sin éxito.';
  }
  return '';
}


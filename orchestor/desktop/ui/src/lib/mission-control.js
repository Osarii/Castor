export const RAICES_PERMITIDAS = Object.freeze(['src/', 'tests/', 'workflows/', 'docs/']);
export const COMANDOS_PRUEBA_PERMITIDOS = Object.freeze([
  'npm test (node --test)',
  'node --test --experimental-test-isolation=none',
]);
export const IMPLEMENTADORES_PERMITIDOS = Object.freeze(['codex', 'antigravity']);

const ETIQUETAS_VEREDICTO = Object.freeze({
  VERIFIED: {
    codigo: 'VERIFIED',
    etiqueta: 'VERIFICADA',
    insignia: 'VERIFIED',
    tono: 'exito',
    descripcion: 'Candidato inmutable, alcance limpio, pruebas aprobadas y auditoría independiente PASS.',
  },
  FAILED: {
    codigo: 'FAILED',
    etiqueta: 'FALLIDA',
    insignia: 'FAILED',
    tono: 'error',
    descripcion: 'Las pruebas deterministas o el presupuesto de reparaciones no permitieron verificar el candidato.',
  },
  BLOCKED: {
    codigo: 'BLOCKED',
    etiqueta: 'BLOQUEADA',
    insignia: 'BLOCKED',
    tono: 'bloqueo',
    descripcion: 'Bloqueo de seguridad o contrato (violación de alcance, candidato alterado o BLOCK del Auditor).',
  },
  RUNNING: {
    codigo: 'RUNNING',
    etiqueta: 'En curso',
    insignia: 'EN CURSO',
    tono: 'curso',
    descripcion: 'La misión se encuentra activa ejecutando agentes o verificaciones.',
  },
  EN_CURSO: {
    codigo: 'EN_CURSO',
    etiqueta: 'En curso',
    insignia: 'EN CURSO',
    tono: 'curso',
    descripcion: 'La misión se encuentra activa ejecutando agentes o verificaciones.',
  },
  CANCELLED: {
    codigo: 'CANCELLED',
    etiqueta: 'Cancelada',
    insignia: 'CANCELLED',
    tono: 'neutro',
    descripcion: 'Corrida cancelada por el operador; nunca puede quedar VERIFIED.',
  },
  PASS: {
    codigo: 'PASS',
    etiqueta: 'APROBADO (PASS)',
    insignia: 'PASS',
    tono: 'exito',
    descripcion: 'El Auditor independiente aprobó el candidato sin hallazgos.',
  },
  REPAIR: {
    codigo: 'REPAIR',
    etiqueta: 'REPARAR (REPAIR)',
    insignia: 'REPAIR',
    tono: 'alerta',
    descripcion: 'El Auditor solicitó reparaciones sobre archivos del alcance S0.',
  },
  BLOCK: {
    codigo: 'BLOCK',
    etiqueta: 'BLOQUEAR (BLOCK)',
    insignia: 'BLOCK',
    tono: 'bloqueo',
    descripcion: 'El Auditor rechazó el candidato por incumplimiento grave.',
  },
});

const MOTIVOS_MOTOR = Object.freeze({
  TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED:
    'Pruebas en sandbox, auditoría de alcance e inspección del Auditor independiente aprobadas.',
  TESTS_FAILED: 'Las pruebas deterministas del contrato S0 fallaron en el sandbox aislado.',
  SCOPE_VIOLATION: 'Se detectaron archivos creados o modificados fuera del write_scope autorizado en S0.',
  CANDIDATE_NOT_IMMUTABLE: 'La huella del candidato cambió durante las pruebas o la auditoría.',
  AUDIT_BLOCK: 'El Auditor independiente emitió un veredicto BLOCK.',
  AUDIT_NOT_PASSED: 'El Auditor independiente no emitió PASS.',
  AUDIT_UNAVAILABLE: 'No se pudo obtener el veredicto del Auditor independiente.',
  OPERATOR_CANCELLED: 'Corrida cancelada manualmente por el operador.',
  PREFLIGHT_AND_PLANNING_COMPLETED: 'Preflight S0 y planificación del Supervisor completados.',
  IMPLEMENTATION_IN_PROGRESS: 'Implementadores trabajando en sus worktrees aislados.',
  MISSION_IN_PROGRESS: 'Misión en curso.',
});

export function formatearVeredicto(valor) {
  const clave = String(valor ?? '').trim().toUpperCase();
  if ( Object.hasOwn(ETIQUETAS_VEREDICTO, clave) ) {
    return ETIQUETAS_VEREDICTO[clave];
  }
  return {
    codigo: clave || 'DESCONOCIDO',
    etiqueta: clave || 'Desconocido',
    insignia: clave || '—',
    tono: 'neutro',
    descripcion: 'Estado sin clasificación registrada.',
  };
}

export function formatearMotivoVeredicto(motivo) {
  if (!motivo || typeof motivo !== 'string') return 'Sin motivo especificado.';
  const limpio = motivo.trim();
  return MOTIVOS_MOTOR[limpio] ?? limpio;
}

export function formatearEstadoServicio(estado) {
  const norm = String(estado ?? '').trim().toLowerCase();
  switch (norm) {
    case 'ok':
    case 'available':
    case 'disponible':
      return { codigo: 'ok', etiqueta: 'Operativo', tono: 'exito' };
    case 'degradado':
    case 'degraded':
      return { codigo: 'degradado', etiqueta: 'Degradado', tono: 'alerta' };
    case 'caido':
    case 'down':
    case 'unavailable':
      return { codigo: 'caido', etiqueta: 'Caído', tono: 'error' };
    default:
      return { codigo: norm || 'desconocido', etiqueta: 'Sin datos', tono: 'neutro' };
  }
}

export function formatearEstadoPc(pc) {
  if (!pc || typeof pc !== 'object') {
    return {
      etiqueta: 'Sin datos de la PC',
      tono: 'neutro',
      resumen: 'No se pudo determinar el estado de Ollama ni del reranker.',
    };
  }
  const ollamaOk = Boolean(pc.ollama?.disponible);
  const rerankerOk = Boolean(pc.reranker?.disponible);
  if (ollamaOk && rerankerOk) {
    return {
      etiqueta: 'PC disponible (Ollama + Reranker)',
      tono: 'exito',
      resumen: 'Ollama (11434) y el reranker bge-reranker-v2-m3 (11435) responden correctamente.',
    };
  }
  if (ollamaOk || rerankerOk) {
    const activo = ollamaOk ? 'Ollama disponible' : 'Reranker disponible';
    const inactivo = ollamaOk ? 'reranker sin respuesta' : 'Ollama sin respuesta';
    return {
      etiqueta: 'PC parcial',
      tono: 'alerta',
      resumen: `${activo}; ${inactivo}.`,
    };
  }
  return {
    etiqueta: 'PC apagada o inaccesible',
    tono: 'error',
    resumen: 'Ni Ollama (11434) ni el reranker (11435) responden desde Castor.',
  };
}

export function formatearDuracion(ms) {
  if (typeof ms !== 'number' || !Number.isFinite(ms) || ms < 0) return 'En curso';
  if (ms < 1000) return `${Math.round(ms)} ms`;
  const segundos = ms / 1000;
  if (segundos < 60) return `${segundos.toFixed(1)} s`;
  const min = Math.floor(segundos / 60);
  const segRest = Math.round(segundos % 60);
  return `${min} min ${segRest} s`;
}

export function formatearNumero(n) {
  if (typeof n !== 'number' || !Number.isFinite(n)) return '0';
  return n.toLocaleString('es-AR');
}

export function calcularPresupuestoInvocaciones(numImplementadores, maxRepairs = 2) {
  if (
    !Number.isInteger(numImplementadores) ||
    numImplementadores < 1 ||
    numImplementadores > IMPLEMENTADORES_PERMITIDOS.length
  ) {
    return null;
  }
  if (!Number.isInteger(maxRepairs) || maxRepairs < 0 || maxRepairs > 2) {
    return null;
  }
  return 1 + numImplementadores + 1 + maxRepairs * (numImplementadores + 1);
}

export function esRutaAlcanceValida(ruta) {
  if (typeof ruta !== 'string' || ruta.length === 0 || ruta.length > 200 || ruta.endsWith('/')) {
    return false;
  }
  if (!RAICES_PERMITIDAS.some((raiz) => ruta.startsWith(raiz))) {
    return false;
  }
  if (/[\x00-\x1f*?[\]{}\\"'`$]/.test(ruta)) {
    return false;
  }
  return ruta
    .split('/')
    .every((parte) => parte.length > 0 && parte !== '.' && parte !== '..' && !parte.startsWith('.'));
}

export function validarManifiestoCliente(textoJson) {
  const errores = [];
  if (typeof textoJson !== 'string' || !textoJson.trim()) {
    return { valido: false, errores: ['El manifiesto S0 está vacío.'], resumen: null };
  }

  let obj;
  try {
    obj = JSON.parse(textoJson.trim());
  } catch (err) {
    return {
      valido: false,
      errores: [`El texto no es un JSON válido: ${err.message}`],
      resumen: null,
    };
  }

  if (!obj || typeof obj !== 'object' || Array.isArray(obj)) {
    return {
      valido: false,
      errores: ['El manifiesto debe ser un objeto JSON en la raíz.'],
      resumen: null,
    };
  }

  if (obj.schema !== undefined && obj.schema !== 'orchestor.e2e-manifest/v1') {
    errores.push(`Esquema inválido: '${obj.schema}' (se esperaba 'orchestor.e2e-manifest/v1').`);
  }

  // 1. project
  const project = obj.project;
  let proyectoId = '';
  let repo = '';
  let baseCommit = '';
  let comandoPruebas = 'npm test (node --test)';

  if (!project || typeof project !== 'object' || Array.isArray(project)) {
    errores.push("Falta el objeto obligatorio 'project'.");
  } else {
    if (typeof project.id !== 'string' || !project.id.trim()) {
      errores.push("Falta 'project.id' (identificador del proyecto).");
    } else {
      proyectoId = project.id.trim();
    }
    if (typeof project.repo !== 'string' || !project.repo.trim()) {
      errores.push("Falta 'project.repo' (ruta del repositorio).");
    } else {
      repo = project.repo.trim();
    }
    if (typeof project.base_commit !== 'string' || !/^[0-9a-f]{40}$/.test(project.base_commit.trim())) {
      errores.push("'project.base_commit' debe ser un SHA-1 hexadecimal de 40 caracteres.");
    } else {
      baseCommit = project.base_commit.trim();
    }
    if (project.test_command !== undefined) {
      if (
        typeof project.test_command !== 'string' ||
        !COMANDOS_PRUEBA_PERMITIDOS.includes(project.test_command)
      ) {
        errores.push(`'project.test_command' no pertenece a la lista cerrada: '${project.test_command}'.`);
      } else {
        comandoPruebas = project.test_command;
      }
    }
  }

  // 2. objective
  let objetivo = '';
  if (typeof obj.objective !== 'string' || !obj.objective.trim()) {
    errores.push("Falta la clave obligatoria 'objective'.");
  } else {
    objetivo = obj.objective.trim();
    if (objetivo.length < 12 || objetivo.length > 1200) {
      errores.push(`'objective' debe tener entre 12 y 1200 caracteres (actual: ${objetivo.length}).`);
    }
    if (/[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]/.test(objetivo)) {
      errores.push("'objective' contiene caracteres de control no permitidos.");
    }
  }

  // 3. assignments
  let rawAssignments = null;
  if (Array.isArray(obj.assignments)) {
    rawAssignments = obj.assignments;
  } else if (
    obj.assignments === undefined &&
    Array.isArray(obj.implementers) &&
    obj.implementers.length === 1 &&
    Array.isArray(obj.authorized_files)
  ) {
    rawAssignments = [
      {
        id: `${obj.implementers[0]}-implementation`,
        agent: obj.implementers[0],
        write_scope: obj.authorized_files,
      },
    ];
  } else {
    errores.push("Falta la lista obligatoria 'assignments' de S0.");
  }

  const asignaciones = [];
  const implementadores = [];
  if (rawAssignments) {
    if (rawAssignments.length < 1 || rawAssignments.length > IMPLEMENTADORES_PERMITIDOS.length) {
      errores.push(`'assignments' debe tener entre 1 y ${IMPLEMENTADORES_PERMITIDOS.length} asignaciones.`);
    }
    const idsVistos = new Set();
    const agentesVistos = new Set();
    const archivosVistos = new Set();

    rawAssignments.forEach((item, idx) => {
      if (!item || typeof item !== 'object' || Array.isArray(item)) {
        errores.push(`assignments[${idx}] debe ser un objeto.`);
        return;
      }
      const id = typeof item.id === 'string' ? item.id.trim() : '';
      if (!/^[a-z0-9][a-z0-9-]{1,40}$/.test(id)) {
        errores.push(`assignments[${idx}].id inválido.`);
      } else if (idsVistos.has(id)) {
        errores.push(`assignments[${idx}].id duplicado: '${id}'.`);
      } else {
        idsVistos.add(id);
      }

      const agent = typeof item.agent === 'string' ? item.agent.trim() : '';
      if (!IMPLEMENTADORES_PERMITIDOS.includes(agent)) {
        errores.push(`assignments[${idx}].agent no permitido: '${agent}'.`);
      } else if (agentesVistos.has(agent)) {
        errores.push(`assignments[${idx}].agent duplicado: '${agent}'.`);
      } else {
        agentesVistos.add(agent);
        implementadores.push(agent);
      }

      const scope = [];
      if (!Array.isArray(item.write_scope) || item.write_scope.length < 1 || item.write_scope.length > 12) {
        errores.push(`assignments[${idx}].write_scope debe tener entre 1 y 12 archivos.`);
      } else {
        item.write_scope.forEach((file, fIdx) => {
          if (!esRutaAlcanceValida(file)) {
            errores.push(
              `Ruta inválida en assignments[${idx}].write_scope[${fIdx}]: '${file}' (sin comodines, bajo src/, tests/, workflows/ o docs/).`
            );
          } else if (archivosVistos.has(file)) {
            errores.push(`Archivo solapado entre asignaciones: '${file}'.`);
          } else {
            archivosVistos.add(file);
            scope.push(file);
          }
        });
      }

      asignaciones.push({ id, agent, write_scope: scope });
    });
  }

  // 4. budget
  let presupuesto = null;
  if (!obj.budget || typeof obj.budget !== 'object' || Array.isArray(obj.budget)) {
    errores.push("Falta el objeto obligatorio 'budget'.");
  } else {
    const b = obj.budget;
    const maxRepairs = b.max_repairs;
    if (!Number.isInteger(maxRepairs) || maxRepairs < 0 || maxRepairs > 2) {
      errores.push("'budget.max_repairs' debe ser un entero entre 0 y 2.");
    }
    const timeoutMs = b.timeout_per_invocation_ms;
    if (!Number.isInteger(timeoutMs) || timeoutMs < 60_000 || timeoutMs > 3_600_000) {
      errores.push("'budget.timeout_per_invocation_ms' debe estar entre 60000 y 3600000 ms.");
    }
    const nImpl = Math.max(1, asignaciones.length);
    const minInv = calcularPresupuestoInvocaciones(nImpl, 0) ?? 3;
    const maxInv =
      calcularPresupuestoInvocaciones(
        nImpl,
        Number.isInteger(maxRepairs) && maxRepairs >= 0 && maxRepairs <= 2 ? maxRepairs : 2
      ) ?? 10;
    const maxProviderInvocations = b.max_provider_invocations;
    if (
      !Number.isInteger(maxProviderInvocations) ||
      maxProviderInvocations < minInv ||
      maxProviderInvocations > maxInv
    ) {
      errores.push(
        `'budget.max_provider_invocations' debe ser un entero entre ${minInv} y ${maxInv}.`
      );
    }
    presupuesto = {
      max_provider_invocations: Number.isInteger(maxProviderInvocations) ? maxProviderInvocations : 0,
      max_repairs: Number.isInteger(maxRepairs) ? maxRepairs : 0,
      timeout_per_invocation_ms: Number.isInteger(timeoutMs) ? timeoutMs : 0,
      presupuesto_calculado: maxInv,
    };
  }

  if (errores.length > 0) {
    return { valido: false, errores, resumen: null };
  }

  return {
    valido: true,
    errores: [],
    resumen: {
      proyecto_id: proyectoId,
      repo,
      base_commit: baseCommit,
      comando_pruebas: comandoPruebas,
      objetivo,
      implementadores,
      asignaciones,
      presupuesto,
    },
  };
}

export function filtrarMisiones(misiones, { proyectoId = '', filtroEstado = 'TODOS', busqueda = '' } = {}) {
  if (!Array.isArray(misiones)) return [];
  const pid = String(proyectoId ?? '').trim();
  const est = String(filtroEstado ?? 'TODOS').trim().toUpperCase();
  const q = String(busqueda ?? '').trim().toLowerCase();

  return misiones.filter((m) => {
    if (!m || typeof m !== 'object') return false;
    if (pid && m.proyecto_id !== pid) return false;
    if (est !== 'TODOS') {
      const mEstado = String(m.estado ?? '').toUpperCase();
      const mVeredicto = String(m.veredicto ?? '').toUpperCase();
      if (est === 'EN_CURSO') {
        if (mEstado !== 'RUNNING' && mVeredicto !== 'EN_CURSO') return false;
      } else if (mEstado !== est && mVeredicto !== est) {
        return false;
      }
    }
    if (q) {
      const texto = [m.id, m.proyecto_nombre, m.proyecto_id, m.objetivo, m.motivo_veredicto]
        .filter(Boolean)
        .join(' ')
        .toLowerCase();
      if (!texto.includes(q)) return false;
    }
    return true;
  });
}

export const MANIFIESTOS_EJEMPLO = Object.freeze([
  {
    id: 'e2e-006',
    titulo: 'E2E_MANIFEST_006 · Eventos e Insights de Mission Control',
    descripcion: 'Misión real 006 con 2 implementadores (codex y antigravity), 4 archivos en alcance y presupuesto de 10 invocaciones.',
    json: JSON.stringify(
      {
        schema: 'orchestor.e2e-manifest/v1',
        name: 'MVP-REAL-001 E2E 006',
        mode: 'mission',
        project: {
          id: 'project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b',
          repo: '/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo',
          base_commit: 'caec839121f9b42d26e71f454929ef7ea3673f12',
          test_command: 'npm test (node --test)',
        },
        implementers: ['codex', 'antigravity'],
        objective:
          "Use the existing src/run-phases.js and src/run-markdown.js; do not modify any existing file. (1) src/mission-control-events.js exports toAgentEvents(runEvents): map ORCHESTOR events provider_started, provider_completed and provider_failed to { type: 'agent.invoked' | 'agent.completed' | 'agent.failed', agent, at, phase }. (2) src/run-insights.js exports runInsights(events): { agents, durations, markdown }.",
        assignments: [
          {
            id: 'codex-events',
            agent: 'codex',
            write_scope: ['src/mission-control-events.js', 'tests/mission-control-events.test.js'],
          },
          {
            id: 'antigravity-insights',
            agent: 'antigravity',
            write_scope: ['src/run-insights.js', 'tests/run-insights.test.js'],
          },
        ],
        budget: {
          max_provider_invocations: 10,
          max_repairs: 2,
          timeout_per_invocation_ms: 900000,
        },
      },
      null,
      2
    ),
  },
  {
    id: 'e2e-sandbox-single',
    titulo: 'Plantilla S0 · Módulo único con Codex',
    descripcion: 'Manifiesto S0 compacto con un implementador (codex) y hasta 1 reparación (presupuesto de 5 invocaciones).',
    json: JSON.stringify(
      {
        schema: 'orchestor.e2e-manifest/v1',
        mode: 'mission',
        project: {
          id: 'project-c41a08e2-119b-4a01-8c33-0f82d91bc210',
          repo: '/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-c41a08e2-119b-4a01-8c33-0f82d91bc210/repo',
          base_commit: '57e9176429aa09f0c229bc1449a80e9911d4a021',
          test_command: 'npm test (node --test)',
        },
        implementers: ['codex'],
        objective:
          'Implementar src/resumen-corrida.js exportando resumirCorrida(eventos) y sus pruebas unitarias en tests/resumen-corrida.test.js usando node:test.',
        assignments: [
          {
            id: 'codex-resumen',
            agent: 'codex',
            write_scope: ['src/resumen-corrida.js', 'tests/resumen-corrida.test.js'],
          },
        ],
        budget: {
          max_provider_invocations: 5,
          max_repairs: 1,
          timeout_per_invocation_ms: 600000,
        },
      },
      null,
      2
    ),
  },
]);

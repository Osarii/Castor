// Deterministic chat: answers only from real workspace and engine state.
// There is no model behind this. Free text is recorded as an objective and the
// reply names the concrete step that is missing; nothing is planned or executed.

const COMMANDS = {
  ayuda: ['ayuda', 'help', '?'],
  estado: ['estado', 'status'],
  plan: ['plan'],
  tareas: ['tareas', 'tasks'],
  proveedores: ['proveedores', 'providers', 'agentes'],
  aislamiento: ['aislamiento', 'isolation'],
  siguiente: ['siguiente', 'next'],
};

export function classify(text) {
  const word = text.trim().toLocaleLowerCase('es').replace(/^\//, '');
  for (const [command, aliases] of Object.entries(COMMANDS)) if (aliases.includes(word)) return command;
  return 'objective';
}

const short = sha => (typeof sha === 'string' ? sha.slice(0, 12) : '—');
const cliLine = p => {
  const c = p.cli;
  const cli = c.status === 'DETECTED' ? `CLI detectada (${c.version})` : c.status === 'NOT_FOUND' ? 'CLI no encontrada en PATH' : c.status === 'DISCOVERY_FAILED' ? `detección fallida (${c.reason})` : 'CLI sin comprobar en esta ejecución del servidor';
  const inference = p.inference.status === 'BLOCKED' ? `inferencia bloqueada (${p.inference.code})` : 'inferencia sujeta a autorización por acción';
  return `• ${p.label}: ${cli}; ${inference}.`;
};

function planMissing(project) {
  if (!project) return 'No hay proyecto seleccionado. Elige un proyecto desechable registrado en el selector; si no hay ninguno, regístralo con `node bin/orchestor-demo-project.mjs` o con `orchestor plan` y el registro local.';
  if (project.status !== 'AVAILABLE') return `El proyecto ${project.label} no está disponible: ${project.reason}.`;
  return null;
}

export function respond({ text, session, project, providers, isolation, objective }) {
  const command = classify(text);
  const missing = planMissing(project);
  switch (command) {
    case 'ayuda':
      return 'Comandos: estado, plan, tareas, proveedores, aislamiento, siguiente. Cualquier otro texto se guarda como objetivo de la sesión. No hay modelo detrás de este chat: responde con el estado real del motor B2.';
    case 'estado': {
      const lines = [`Sesión ${session.id.slice(0, 8)} abierta, sin permisos concedidos.`];
      lines.push(missing ?? `Proyecto ${project.label}: plan ${short(project.plan_hash)}, ${project.approved_at ? 'aprobado' : 'pendiente de aprobación humana'}, integridad ${project.integrity}.`);
      lines.push(`Aislamiento: ${isolation.status} (${isolation.code}).`);
      return lines.join('\n');
    }
    case 'plan':
      if (missing) return missing;
      return [`Objetivo del plan: ${project.plan.objective}`, `SHA del plan: ${project.plan_hash}`, `Base: ${project.base_sha}`, `Estado: ${project.approved_at ? `aprobado el ${project.approved_at}` : 'sin aprobar. Requiere la frase I_APPROVE_ORCHESTOR_PLAN ligada a este SHA.'}`, `Olas del DAG: ${project.waves ? project.waves.map((w, i) => `${i + 1}: ${w.join(', ')}`).join(' | ') : project.dag_error}`].join('\n');
    case 'tareas':
      if (missing) return missing;
      return project.plan.tasks.map(t => `• ${t.id} (${t.provider.name}): ${project.tasks[t.id]?.status ?? 'DESCONOCIDO'}${t.depends_on.length ? `, depende de ${t.depends_on.join(', ')}` : ''}`).join('\n');
    case 'proveedores':
      return [...providers.map(cliLine), 'Abrir esta sesión no ejecuta Claude ni Codex.'].join('\n');
    case 'aislamiento':
      return `Aislamiento de ejecución: ${isolation.status} (${isolation.code}). Evidencia: ${isolation.evidence}. Mientras no exista un lanzador verificado, el motor rechaza cualquier inferencia de proveedor.`;
    case 'siguiente':
      if (missing) return missing;
      if (!project.approved_at) return 'El plan no está aprobado; el motor rechazará preparar tareas (PLAN_APPROVAL_REQUIRED). Apruébalo primero en el panel de aprobaciones.';
      return 'Usa «Preparar siguiente tarea» en el panel de aprobaciones. Crea un worktree desechable y se detiene en AWAITING_INFERENCE_APPROVAL; no invoca ningún proveedor.';
    default: {
      const lines = [`Objetivo #${objective.seq} guardado en la sesión.`];
      lines.push('ORCHESTOR B2 no tiene un Director de planificación autorizado, así que no puede convertir este objetivo en un plan por sí mismo ni poner agentes a escribir código.');
      lines.push('Pasos reales que faltan:');
      lines.push('1. Un plan orchestor.plan/v2 registrado sobre un repositorio desechable (`orchestor plan`).');
      lines.push('2. Tu aprobación humana ligada al SHA del plan y al SHA base.');
      lines.push(`3. Aislamiento verificado para la inferencia; hoy el motor informa ${isolation.code}.`);
      if (/\bjcvh\b/i.test(text)) lines.push('JCVH no está registrado como proyecto en B3: no se clona, construye ni modifica.');
      return lines.join('\n');
    }
  }
}

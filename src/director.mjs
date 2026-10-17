// Offline Director: turns an explicit, operator-written Markdown template into
// a Plan v2 candidate. It never executes or follows text in the document.
import { createHash } from 'node:crypto';
import { planHash, validatePlan } from './contracts.mjs';
import { validateDag } from './dag.mjs';

export const DIRECTOR_SCHEMA = 'orchestor.director/v1';
export const MAX_SPECIFICATION_BYTES = 96 * 1024;
const digest = value => createHash('sha256').update(value).digest('hex');
const clean = value => typeof value === 'string' ? value.trim() : '';

function requirements(markdown) {
  const found = []; let section = 'Documento';
  for (const raw of markdown.split(/\r?\n/)) {
    const heading = /^(#{1,6})\s+(.+?)\s*$/.exec(raw);
    if (heading) { section = heading[2]; continue; }
    const bullet = /^\s*[-*]\s+(.+?)\s*$/.exec(raw);
    if (bullet && bullet[1].length <= 500) found.push({ text: bullet[1], section });
  }
  return found.slice(0, 128);
}

function taskBlocks(markdown) {
  const matches = [...markdown.matchAll(/^###\s+([a-z0-9][a-z0-9-]{2,63})\s*$([\s\S]*?)(?=^###\s+|(?![\s\S]))/gmi)];
  return matches.map(match => ({ id: match[1].toLowerCase(), text: match[2], section: `Tareas / ${match[1]}` }));
}
function field(block, label) {
  const match = new RegExp(`^\\s*[-*]\\s*${label}:\\s*(.+?)\\s*$`, 'im').exec(block);
  return clean(match?.[1]);
}
function list(block, label) {
  return [...block.matchAll(new RegExp(`^\\s*[-*]\\s*${label}:\\s*(.+?)\\s*$`, 'gim'))].map(match => clean(match[1])).filter(Boolean);
}
function csv(value) { return value && value.toLowerCase() !== 'none' ? value.split(',').map(clean).filter(Boolean) : []; }
function command(value) { return value.split(/\s+/).filter(Boolean); }

/** Compile only the documented template fields; unknown text remains evidence. */
export function compileBrief({ objective, specification }) {
  const input = { objective: clean(objective), specification: typeof specification === 'string' ? specification : '' };
  const gaps = []; const evidence = requirements(input.specification);
  if (input.objective.length < 12) gaps.push({ code: 'OBJECTIVE_REQUIRED', message: 'Indica un objetivo de al menos 12 caracteres.', section: 'Objetivo' });
  if (!input.specification.trim()) return { schema: DIRECTOR_SCHEMA, status: 'NEEDS_INPUT', objective: input.objective, requirements: [], gaps: [...gaps, { code: 'SPECIFICATION_REQUIRED', message: 'Pega una especificación Markdown o importa un Plan v2.', section: 'Especificación' }], plan: null, plan_sha: null, source_sha: digest(input.specification) };
  if (Buffer.byteLength(input.specification, 'utf8') > MAX_SPECIFICATION_BYTES) return { schema: DIRECTOR_SCHEMA, status: 'NEEDS_INPUT', objective: input.objective, requirements: evidence, gaps: [...gaps, { code: 'SPECIFICATION_TOO_LARGE', message: 'La especificación supera el límite permitido.', section: 'Especificación' }], plan: null, plan_sha: null, source_sha: digest(input.specification) };
  const blocks = taskBlocks(input.specification);
  if (!blocks.length) gaps.push({ code: 'TASKS_REQUIRED', message: 'Usa ## Tareas y un encabezado ### id-de-tarea por tarea.', section: 'Tareas' });
  const tasks = blocks.map(block => {
    const owner = field(block.text, 'Owner'); const write_scope = csv(field(block.text, 'Write scope'));
    const depends_on = csv(field(block.text, 'Depends on')); const acceptance_criteria = list(block.text, 'Acceptance');
    const name = field(block.text, 'Provider'); const model = field(block.text, 'Model');
    const timeout_ms = Number(field(block.text, 'Timeout ms')); const context_bytes = Number(field(block.text, 'Context bytes')); const output_bytes = Number(field(block.text, 'Output bytes'));
    const verification_commands = list(block.text, 'Verify').map(command);
    if (!owner || !write_scope.length || !acceptance_criteria.length || !name || !model || !timeout_ms || !context_bytes || !output_bytes || !verification_commands.length) gaps.push({ code: 'TASK_FIELDS_REQUIRED', message: `La tarea ${block.id} necesita Owner, Write scope, Acceptance, Provider, Model, los tres presupuestos y Verify.`, section: block.section });
    return { id: block.id, owner, write_scope, depends_on, acceptance_criteria, provider: { name, model, budget: { timeout_ms, context_bytes, output_bytes } }, verification_commands };
  });
  let plan = null;
  if (!gaps.length) {
    try { plan = validatePlan({ schema: 'orchestor.plan/v2', objective: input.objective, disposable_only: true, tasks }); validateDag(plan); }
    catch (error) { gaps.push({ code: error.message.replace(/^ORCH_M05B1_/, ''), message: 'El contrato Plan v2 rechazó el borrador; corrige los campos indicados.', section: 'Validación del contrato' }); }
  }
  return { schema: DIRECTOR_SCHEMA, status: gaps.length ? 'NEEDS_INPUT' : 'VALID', objective: input.objective, requirements: evidence, gaps, plan, plan_sha: plan ? planHash(plan) : null, source_sha: digest(input.specification) };
}

export function importPlan(plan) {
  try {
    const checked = validatePlan(plan); validateDag(checked);
    return { schema: DIRECTOR_SCHEMA, status: 'VALID', objective: checked.objective, requirements: [], gaps: [], plan: checked, plan_sha: planHash(checked), source_sha: digest(JSON.stringify(plan)) };
  } catch (error) {
    return { schema: DIRECTOR_SCHEMA, status: 'NEEDS_INPUT', objective: '', requirements: [], gaps: [{ code: error.message.replace(/^ORCH_M05B1_/, ''), message: 'El Plan v2 importado no pasó la validación real.', section: 'Importación' }], plan: null, plan_sha: null, source_sha: digest(JSON.stringify(plan)) };
  }
}

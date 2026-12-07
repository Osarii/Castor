import type { SpanTraza } from './trazaModelo';
import { resumenArchivo } from './trazaResumen';

export type DatosSpan = Pick<SpanTraza, 'label' | 'kind' | 'detail' | 'resumen' | 'comando' | 'salida' | 'tokens'>;
export type EventoTraza =
  | ({ tipo: 'span'; clave: string; estado: SpanTraza['status']; padre?: string; argumento?: string;
      delta?: string; implicito?: boolean; paralelo?: boolean; duracion?: number; codigo?: number } & DatosSpan)
  | { tipo: 'resultado'; clave: string; estado: 'ok' | 'error'; detalle?: string }
  | { tipo: 'invocacion'; estado?: 'error'; detalle?: string; tokens?: number; duracion?: number };

function objeto(valor: unknown): Record<string, unknown> {
  return valor && typeof valor === 'object' ? valor as Record<string, unknown> : {};
}

const texto = (valor: unknown) => typeof valor === 'string' ? valor : undefined;
const numero = (valor: unknown) => typeof valor === 'number' && Number.isFinite(valor) ? valor : undefined;
const lista = (valor: unknown): unknown[] => Array.isArray(valor) ? valor : [];
export const breve = (valor?: string) => valor?.trim().replace(/\s+/g, ' ').slice(0, 120) || undefined;

function tokens(uso: unknown) {
  const u = objeto(uso);
  const entrada = numero(u.input_tokens);
  const salida = numero(u.output_tokens);
  return entrada != null || salida != null ? (entrada ?? 0) + (salida ?? 0) : undefined;
}

export type EventoLlamada =
  | { tipo: 'turno-inicio' | 'turno-fin' | 'total'; tokens?: number; duracion?: number; error?: boolean }
  | { tipo: 'subagente-inicio' | 'subagente-fin'; id: string; detalle?: string; error?: boolean };

/** Proyecta solo límites de llamadas y mediciones explícitas de los proveedores. */
export function leerLlamadas(cuerpo: string): EventoLlamada[] {
  if (!cuerpo.trimStart().startsWith('{')) return [];
  let e: Record<string, unknown>;
  try { e = objeto(JSON.parse(cuerpo)); } catch { return []; }
  if (e.type === 'turn.started') return [{ tipo: 'turno-inicio' }];
  if (e.type === 'turn.completed' || e.type === 'turn.failed') {
    return [{ tipo: 'turno-fin', tokens: tokens(e.usage), duracion: numero(e.duration_ms), error: e.type === 'turn.failed' }];
  }
  if (e.type === 'result' || e.event === 'result') {
    const agy = e.event === 'result';
    const resultado = agy ? objeto(e.result) : e;
    const error = agy ? resultado.status != null && resultado.status !== 'SUCCESS' : e.is_error === true;
    const uso = objeto(resultado.usage);
    const base = tokens(uso);
    const cache = numero(uso.cache_read_input_tokens ?? uso.cache_read_tokens);
    const escritura = numero(uso.cache_creation_input_tokens ?? uso.cache_write_tokens);
    const total = base != null || cache != null || escritura != null
      ? (base ?? 0) + (cache ?? 0) + (escritura ?? 0) : undefined;
    return [{ tipo: 'total', error, tokens: error && total === 0 ? undefined : total, duracion: numero(resultado.duration_ms) }];
  }
  if (e.type !== 'assistant' && e.type !== 'user') return [];
  return lista(objeto(e.message).content).flatMap((valor): EventoLlamada[] => {
    const bloque = objeto(valor);
    const id = texto(bloque.id);
    if (e.type === 'assistant' && bloque.type === 'tool_use' && id && (bloque.name === 'Task' || bloque.name === 'Agent')) {
      return [{ tipo: 'subagente-inicio', id, detalle: breve(texto(objeto(bloque.input).description)) }];
    }
    const vinculo = texto(bloque.tool_use_id);
    return e.type === 'user' && bloque.type === 'tool_result' && vinculo
      ? [{ tipo: 'subagente-fin', id: vinculo, error: bloque.is_error === true }] : [];
  });
}

/** Deja las últimas carpetas de una ruta: lo importante de «/Users/x/proy/src/a.ts» es «src/a.ts». */
export function rutaCorta(ruta?: string) {
  if (!ruta) return undefined;
  const partes = ruta.split('/').filter(Boolean);
  return partes.length > 3 ? `…/${partes.slice(-3).join('/')}` : ruta;
}

/** Quita el envoltorio del shell y el prefijo `rtk` para mostrar el comando que importa. */
export function comandoLimpio(comando?: string) {
  const sin = comando?.replace(/^\/bin\/(?:ba|z)?sh\s+-lc\s+(['"])([\s\S]*)\1$/, '$2').replace(/^rtk\s+(?:proxy\s+)?/, '');
  return sin?.trim() || undefined;
}

export function etiquetaComando(comando?: string) {
  return /(?:^|[\s"';&|])(?:test|pytest|vitest|jest|unittest|nose2)(?=$|[\s"';&|:])/i.test(comando ?? '')
    ? 'Ejecutó pruebas' : 'Ejecutó comando';
}

function agy(tipo: string): DatosSpan {
  if (tipo === 'agent_response') return { label: 'Respondió', kind: 'model' };
  if (/file|read|write|edit/i.test(tipo)) {
    const label = /read/i.test(tipo) ? 'Leyó archivo' : /write/i.test(tipo) ? 'Escribió archivo'
      : /edit/i.test(tipo) ? 'Editó archivo' : 'Procesó archivo';
    return { label, kind: 'io' };
  }
  if (/command/i.test(tipo)) return { label: 'Ejecutó comando', kind: 'tool' };
  if (/tool|run/i.test(tipo)) return { label: 'Ejecutó herramienta', kind: 'tool' };
  if (/plan|thought|thinking|response/i.test(tipo)) {
    return { label: /plan/i.test(tipo) ? 'Planificó' : /response/i.test(tipo) ? 'Respondió' : 'Razonó', kind: 'model' };
  }
  if (/agent/i.test(tipo)) return { label: 'Invocó subagente', kind: 'agent' };
  return { label: tipo.replaceAll('_', ' '), kind: 'io' };
}

function agyHerramienta(nombre: string, parametros: Record<string, unknown>): DatosSpan {
  const ruta = rutaCorta(texto(parametros.Path) ?? texto(parametros.AbsolutePath) ?? texto(parametros.TargetFile));
  switch (nombre) {
    case 'write_file': return { kind: 'io', label: 'Escribió archivo', detail: ruta, resumen: resumenArchivo('Escribió', ruta) };
    case 'read_file': return { kind: 'io', label: 'Leyó archivo', detail: ruta, resumen: resumenArchivo('Leyó', ruta) };
    case 'edit_file': return { kind: 'io', label: 'Editó archivo', detail: ruta, resumen: resumenArchivo('Editó', ruta) };
    case 'run_command': {
      const comando = comandoLimpio(texto(parametros.CommandLine));
      return { kind: 'tool', label: etiquetaComando(comando), detail: comando, comando: texto(parametros.CommandLine) };
    }
    case 'search_web': return { kind: 'tool', label: 'Buscó en la web', detail: texto(parametros.query) };
    case 'update_steps': {
      const primero = objeto(lista(parametros.steps)[0]);
      return { kind: 'tool', label: 'Actualizó el plan', detail: texto(primero.title) };
    }
    case 'run_workflow': return { kind: 'tool', label: 'Ejecutó un script', detail: texto(parametros.Description) };
    default: return { kind: 'tool', label: `Usó ${nombre.replaceAll('_', ' ')}`, detail: ruta };
  }
}

function codex(item: Record<string, unknown>): DatosSpan & { argumento?: string; codigo?: number } {
  const tipo = texto(item.type) ?? 'acción';
  switch (tipo) {
    case 'command_execution': {
      const comando = comandoLimpio(texto(item.command));
      const codigo = numero(item.exit_code);
      const salida = texto(item.aggregated_output);
      return { kind: 'tool', label: etiquetaComando(comando), argumento: comando,
        comando: texto(item.command), salida, codigo,
        detail: codigo != null && codigo !== 0 ? `código ${codigo} · ${comando ?? ''}` : comando };
    }
    case 'file_change': {
      const cambios = lista(item.changes);
      const cambio = objeto(cambios[0]);
      const resumen = cambios.length > 1 ? `Editó ${cambios.length} archivos` : resumenArchivo('Editó',
        rutaCorta(texto(cambio.path)), numero(cambio.added_lines), numero(cambio.removed_lines));
      return { kind: 'io', label: `Editó ${cambios.length} ${cambios.length === 1 ? 'archivo' : 'archivos'}`,
        resumen, detail: cambios.map(c => rutaCorta(texto(objeto(c).path))).filter(Boolean).join(', ') };
    }
    case 'agent_message': return { kind: 'model', label: 'Respondió', detail: texto(item.text) };
    case 'reasoning': return { kind: 'model', label: 'Razonó', detail: texto(item.text) };
    case 'mcp_tool_call': {
      const herramienta = texto(item.tool);
      return { kind: 'tool', label: herramienta ? `Usó ${herramienta}` : 'Usó herramienta',
        argumento: JSON.stringify(item.arguments), detail: texto(objeto(item.error).message) ?? texto(item.server) };
    }
    case 'web_search': {
      const accion = texto(objeto(item.action).type);
      const consulta = texto(item.query) || texto(objeto(item.action).url);
      return { kind: 'tool', label: accion === 'open_page' ? 'Abrió una página web' : 'Buscó en la web', argumento: consulta, detail: consulta };
    }
    default: return { kind: 'io', label: tipo.replaceAll('_', ' '), resumen: 'Registró una acción', detail: texto(item.text) };
  }
}

function claudeHerramienta(nombre: string, entrada: unknown): DatosSpan & { argumento?: string } {
  const datos = objeto(entrada);
  const ruta = texto(datos.file_path);
  const argumento = texto(datos.command) ?? ruta ?? texto(datos.pattern) ?? texto(datos.query)
    ?? texto(datos.url) ?? texto(datos.description) ?? JSON.stringify(entrada);
  switch (nombre) {
    case 'Read': return { kind: 'io', label: 'Leyó archivo', detail: ruta, argumento, resumen: resumenArchivo('Leyó', rutaCorta(ruta)) };
    case 'Write': return { kind: 'io', label: 'Escribió archivo', detail: ruta, argumento, resumen: resumenArchivo('Escribió', rutaCorta(ruta)) };
    case 'Edit':
    case 'MultiEdit': return { kind: 'io', label: 'Editó archivo', detail: ruta, argumento, resumen: resumenArchivo('Editó', rutaCorta(ruta)) };
    case 'Bash': return { kind: 'tool', label: etiquetaComando(argumento), detail: argumento, argumento, comando: texto(datos.command) };
    case 'Grep':
    case 'Glob': return { kind: 'tool', label: 'Buscó', detail: argumento, argumento };
    case 'WebSearch':
    case 'WebFetch': return { kind: 'tool', label: 'Consultó la web', detail: argumento, argumento };
    case 'Agent':
    case 'Task': return { kind: 'agent', label: 'Invocó subagente', detail: texto(datos.description) };
    case 'TodoWrite': return { kind: 'tool', label: 'Actualizó la lista de tareas', argumento };
    default: return { kind: 'tool', label: `Usó ${nombre}`, argumento };
  }
}

function estadoPasoAgy(
  paso: Record<string, unknown>,
  statusEvento: unknown,
  codigo?: number,
): SpanTraza['status'] {
  const estadoAgy = texto(paso.state)?.toUpperCase();
  const status = paso.status ?? statusEvento;
  if (estadoAgy === 'ERROR' || status === 'failed' || status === 'error' || (codigo != null && codigo !== 0)) {
    return 'error';
  }
  const terminado = estadoAgy === 'DONE' || status === 'completed' || status === 'ok' || status === 'success' || codigo != null;
  return terminado ? 'ok' : 'running';
}

function duracionPasoAgy(paso: Record<string, unknown>): number | undefined {
  const ms = numero(paso.duration_ms);
  if (ms != null) return ms;
  const segundos = numero(paso.duration_seconds);
  return segundos != null ? segundos * 1000 : undefined;
}

function resumenPasoAgy(
  datos: DatosSpan,
  paso: Record<string, unknown>,
  parametros: Record<string, unknown>,
): string | undefined {
  const ruta = rutaCorta(texto(paso.path) ?? texto(parametros.Path));
  const accionArchivo = datos.label.split(' ')[0];
  return ruta && ['Leyó', 'Editó', 'Escribió'].includes(accionArchivo)
    ? resumenArchivo(accionArchivo, ruta)
    : datos.resumen;
}

function leerPasoAgy(evento: Record<string, unknown>): EventoTraza[] {
  const paso = objeto(evento.step_update);
  const tipo = texto(paso.step_type);
  if (!tipo || numero(paso.step_index) == null || tipo === 'user_input' || tipo === 'system_message') return [];
  const info = objeto(paso.tool_info);
  const herramienta = texto(paso.tool_name) ?? texto(info.name);
  const parametros = objeto(info.parameters);
  const datos = tipo === 'tool' && herramienta ? agyHerramienta(herramienta, parametros) : agy(tipo);
  const codigo = numero(paso.exit_code);
  const estado = estadoPasoAgy(paso, evento.status, codigo);
  return [{
    tipo: 'span',
    ...datos,
    clave: `agy:${paso.conversation_id ?? ''}:${paso.step_index}`,
    estado,
    delta: texto(paso.text_delta),
    resumen: resumenPasoAgy(datos, paso, parametros),
    comando: datos.comando ?? texto(paso.command),
    salida: texto(paso.output) ?? texto(info.output),
    codigo,
    tokens: tokens(paso.usage),
    detail: texto(paso.error) ?? (estado === 'error' && codigo != null ? `código ${codigo}` : datos.detail),
    argumento: datos.detail,
    implicito: true,
    duracion: duracionPasoAgy(paso),
  }];
}

function estadoItemCodex(item: Record<string, unknown>, tipoEvento: unknown): SpanTraza['status'] {
  const codigo = numero(item.exit_code);
  if (item.status === 'failed' || item.status === 'error' || (codigo != null && codigo !== 0)) return 'error';
  if (item.status === 'cached') return 'cached';
  if (tipoEvento === 'item.completed') return 'ok';
  if (item.status === 'queued') return 'queued';
  return 'running';
}

function leerItemCodex(evento: Record<string, unknown>, id: string): EventoTraza[] {
  const item = objeto(evento.item);
  if (!texto(item.type)) return [];
  // Búsquedas vacías (query "" y acción «other») son solo el aviso de que Codex empezó a buscar.
  if (item.type === 'web_search' && !texto(item.query) && !texto(objeto(item.action).url)) return [];
  return [{
    tipo: 'span',
    ...codex(item),
    clave: `codex:${texto(item.id) ?? id}`,
    estado: estadoItemCodex(item, evento.type),
    tokens: tokens(item.usage),
    duracion: numero(item.duration_ms),
  }];
}

function leerErrorInvocacion(evento: Record<string, unknown>): EventoTraza {
  return {
    tipo: 'invocacion',
    estado: 'error',
    detalle: texto(evento.message)
      ?? texto(objeto(evento.error).message)
      ?? texto(evento.error)
      ?? 'La invocación falló',
  };
}

function leerResultadoInvocacion(evento: Record<string, unknown>): EventoTraza {
  const base: EventoTraza = {
    tipo: 'invocacion',
    tokens: tokens(evento.usage),
    duracion: numero(evento.duration_ms),
  };
  if (evento.is_error === true) {
    return { ...base, estado: 'error', detalle: texto(evento.result) ?? 'La invocación falló' };
  }
  return base;
}

function leerBloquesClaudeAssistant(evento: Record<string, unknown>, id: string): EventoTraza[] {
  const mensaje = objeto(evento.message);
  const padre = texto(evento.parent_tool_use_id);
  const padreClave = padre ? `claude:${padre}` : undefined;
  return lista(mensaje.content).flatMap((valor, i): EventoTraza[] => {
    const bloque = objeto(valor);
    const clave = `claude:${texto(bloque.id) ?? `${texto(mensaje.id) ?? id}:${i}`}`;
    if (bloque.type === 'tool_use') {
      return [{
        tipo: 'span',
        clave,
        padre: padreClave,
        estado: 'running',
        ...claudeHerramienta(texto(bloque.name) ?? 'herramienta', bloque.input),
      }];
    }
    if (bloque.type !== 'text' && bloque.type !== 'thinking') return [];
    const pensando = bloque.type === 'thinking';
    return [{
      tipo: 'span',
      clave,
      padre: padreClave,
      estado: 'running',
      implicito: true,
      kind: 'model',
      label: pensando ? 'Razonó' : 'Respondió',
      detail: texto(pensando ? bloque.thinking : bloque.text),
    }];
  });
}

function leerBloquesClaudeUser(evento: Record<string, unknown>): EventoTraza[] {
  return lista(objeto(evento.message).content).flatMap((valor): EventoTraza[] => {
    const bloque = objeto(valor);
    const clave = texto(bloque.tool_use_id);
    if (bloque.type !== 'tool_result' || !clave) return [];
    const detalle = texto(bloque.content)
      ?? lista(bloque.content).map(p => texto(objeto(p).text)).filter(Boolean).join('\n');
    return [{
      tipo: 'resultado',
      clave: `claude:${clave}`,
      estado: bloque.is_error === true ? 'error' : 'ok',
      detalle,
    }];
  });
}

/** null señala texto libre. Un arreglo vacío señala un evento sin actividad visible. */
export function leerEventos(cuerpo: string, id: string): EventoTraza[] | null {
  let valor: unknown;
  try { valor = JSON.parse(cuerpo); } catch { return null; }
  const evento = objeto(valor);
  if (evento.event === 'step_update' || evento.step_update) return leerPasoAgy(evento);
  if (evento.event === 'result') return [];

  switch (evento.type) {
    case 'item.started':
    case 'item.updated':
    case 'item.completed':
      return leerItemCodex(evento, id);
    case 'turn.completed':
      return [{ tipo: 'invocacion', tokens: tokens(evento.usage) }];
    case 'turn.failed':
    case 'error':
      return [leerErrorInvocacion(evento)];
    case 'result':
      return [leerResultadoInvocacion(evento)];
    case 'assistant':
      return leerBloquesClaudeAssistant(evento, id);
    case 'user':
      return leerBloquesClaudeUser(evento);
    default:
      return [];
  }
}

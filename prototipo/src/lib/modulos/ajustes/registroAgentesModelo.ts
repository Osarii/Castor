import type { EstadoAgente, InstalacionAgente, LlaveAgente } from '$lib/servicios/registroAgentes';
import { aliasAgente, type AgenteActivo, type estadoAgente } from '$lib/shell/armazonModelo';
import type { CuentaCodex, ProveedorCuenta } from '$lib/servicios/cuentasCodex';
import type { FilaConsumo } from '$lib/servicios/consumo';
import type { TareaProyecto } from '../hoy/hoyModelo';
import { fechaRelativa } from '../asistente/conversarPaginaModelo';

export const gruposAgentes = {
  trabajando: 'Agentes trabajando',
  listos: 'Listos para usar',
  pendientes: 'Necesitan algo',
  api: 'Servicios por API',
  ausentes: 'Disponibles para instalar',
} as const;
export type GrupoAgentes = keyof typeof gruposAgentes;
export const textosAccion = {
  sesion: 'Iniciar sesión', llave: 'Agregar llave', reemplazar: 'Reemplazar llave',
  activar: 'Activar llave', comprobar: 'Comprobar acceso', probar: 'Probar',
  instalar: 'Cómo instalar', configurar: 'Configurar agente',
} as const;
export type AccionAgente = keyof typeof textosAccion;

export const guias: Readonly<Record<string, string>> = {
  codex: 'https://github.com/openai/codex#getting-started',
  claude: 'https://code.claude.com/docs/en/setup',
  gemini: 'https://github.com/google-gemini/gemini-cli',
  antigravity: 'https://antigravity.google/docs/cli-getting-started',
  grok: 'https://docs.grok.com/build/overview',
  opencode: 'https://opencode.ai/docs/',
  cursor: 'https://cursor.com/cli',
  copilot: 'https://github.com/github/copilot-cli',
  ollama: 'https://ollama.com/download',
};

export const proveedorLlave: Readonly<Partial<Record<string, string>>> = {
  claude: 'anthropic', codex: 'openai', gemini: 'google', deepseek: 'deepseek', openrouter: 'openrouter',
};
export const proveedorCuenta: Readonly<Partial<Record<string, ProveedorCuenta>>> = {
  claude: 'claude', codex: 'codex', antigravity: 'agy',
};

export function perfilAgente(cuentas?: readonly CuentaCodex[]) {
  return cuentas?.find(c => c.elegida && c.sesion_iniciada) ?? cuentas?.find(c => c.predeterminada);
}

type Acceso = { activo: boolean; motivo?: string; accion?: AccionAgente };
export function accesoAgente(agente: EstadoAgente, llave?: LlaveAgente, llaveroLeido = false, ollamaDisponible?: boolean): Acceso {
  if (!agente.api && !agente.instalado) return {
    activo: false, motivo: 'Quimera no encontró el ejecutable.',
    accion: agente.id === 'personalizado' ? 'configurar' : guias[agente.id] ? 'instalar' : undefined,
  };
  if (agente.api && !llave) return llaveroLeido
    ? { activo: false, motivo: 'Falta una llave de API', accion: 'llave' }
    : { activo: false, motivo: 'Llavero sin comprobar', accion: 'comprobar' };
  if (llave && (agente.api || agente.id === 'gemini' || llave.modo === 'api_key')) {
    if (llave.estado === 'invalida') return { activo: false, motivo: 'Llave inválida', accion: 'reemplazar' };
    if (llave.modo !== 'api_key') return { activo: false, motivo: 'Llave desactivada', accion: 'activar' };
    if (llave.estado === 'sin_probar') return { activo: false, motivo: 'Llave sin comprobar', accion: 'comprobar' };
    return { activo: true, accion: 'probar' };
  }
  if (agente.id === 'ollama') return ollamaDisponible
    ? { activo: true, accion: 'probar' }
    : { activo: false, motivo: ollamaDisponible === false ? 'No se pudo conectar con Ollama' : 'Servicio local sin comprobar', accion: 'comprobar' };
  if (agente.id === 'personalizado') return { activo: true, accion: 'configurar' };
  if (!agente.planifica) return { activo: false, motivo: 'La integración con Quimera está pendiente.' };
  if (agente.estado_sesion === 'sesion_activa') return { activo: true, accion: 'probar' };
  if (agente.estado_sesion === 'sin_sesion') return { activo: false, motivo: 'Sesión sin iniciar', accion: 'sesion' };
  if (agente.id === 'gemini' && llaveroLeido && !llave) return { activo: false, motivo: 'Falta una llave de Google', accion: 'llave' };
  return { activo: false, motivo: agente.estado_sesion === 'error_de_ejecucion' ? 'Falló la comprobación de acceso' : 'Acceso sin comprobar', accion: 'comprobar' };
}

type EstadoActividad = Pick<ReturnType<typeof estadoAgente>, 'estado' | 'motivo'> &
  Partial<Pick<ReturnType<typeof estadoAgente>, 'actividad' | 'subtitulo' | 'modelo'>>;

export function presentarAgente(agente: EstadoAgente, acceso: Acceso, actividad?: EstadoActividad, actividadVerificada = true) {
  const trabajando = actividadVerificada && actividad?.estado === 'Trabajando';
  const motivoMotor = actividad?.estado === 'Requiere atención' ? actividad.motivo : undefined;
  const grupo: GrupoAgentes = trabajando ? 'trabajando' : agente.api ? 'api' : !agente.instalado ? 'ausentes'
    : acceso.activo && !motivoMotor ? 'listos' : 'pendientes';
  const motivo = trabajando ? undefined : motivoMotor ?? acceso.motivo ??
    (acceso.activo && !actividadVerificada ? 'Actividad sin comprobar' : undefined);
  const estado = trabajando ? 'Trabajando' : motivo || !acceso.activo ? 'Requiere atención' : 'En reposo';
  return { ...agente, ...acceso, grupo, estado, motivo, accion: motivoMotor && acceso.activo ? 'comprobar' as const : acceso.accion,
    actividad: trabajando ? actividad.actividad : undefined, subtitulo: trabajando ? actividad.subtitulo : undefined,
    modelo: trabajando ? actividad.modelo : undefined };
}
export type FilaAgente = ReturnType<typeof presentarAgente>;

/** El inventario conserva sus estados. Estas secciones ordenan cómo se muestran. */
export function agruparFilasAgentes(filas: readonly FilaAgente[]) {
  const grupos: Record<GrupoAgentes, FilaAgente[]> = { trabajando: [], listos: [], pendientes: [], api: [], ausentes: [] };
  for (const fila of filas) {
    let grupo = fila.grupo;
    if (grupo === 'api' && fila.activo) grupo = fila.estado === 'Requiere atención' ? 'pendientes' : 'listos';
    else if (grupo === 'api' && (fila.accion === 'reemplazar' || fila.accion === 'activar')) grupo = 'pendientes';
    grupos[grupo].push(fila);
  }
  return grupos;
}

export function motivoVisibleAgente(fila: FilaAgente) {
  if (!fila.motivo) return;
  if (fila.accion === 'sesion') return 'Iniciá sesión para usar este agente.';
  if (fila.accion === 'reemplazar') return 'La llave no funciona. Reemplazala para volver a usar este agente.';
  if (fila.accion === 'activar') return 'Activá la llave para usar este agente.';
  if (fila.accion === 'llave' && !fila.api) return 'Agregá una llave para usar este agente.';
  if (fila.estado_sesion === 'error_de_ejecucion' && fila.accion === 'comprobar' && !fila.activo) return 'Falló el acceso. Revisá los permisos y la instalación.';
  return fila.motivo;
}

export function tituloActividadAgente(trabajo: AgenteActivo, tareas: readonly TareaProyecto[]) {
  const destino = trabajo.fase?.destino;
  const tarea = destino && tareas.find(t => t.proyecto.id === destino[0] && t.id === destino[1]);
  const fase = tarea && tarea.objetivo.tareas.find(f => f.id === destino[2]);
  return fase?.plan_fase?.titulo?.trim() || fase?.criterio?.trim() || trabajo.fase?.texto || trabajo.objetivo || 'Fase sin título';
}

export const seleccionarAgente = (filas: readonly FilaAgente[], id: string) => filas.find(fila => fila.id === id);

export function camposConfiguracion(fila: FilaAgente, instalacion?: InstalacionAgente | null, modelos?: string[], sugeridos?: string[]) {
  return [
    ['Ejecutable', instalacion?.ruta], ['Versión', instalacion?.version],
    ['Modelos disponibles', modelos?.join('\n')], ['Modelos sugeridos', sugeridos?.join('\n')],
    ['Capacidades en Quimera', capacidadesAgente(fila)],
  ].filter((campo): campo is [string, string] => !!campo[1]?.trim() && campo[1] !== 'Sin dato');
}

export function destinosHistorialAgentes(tareas: readonly TareaProyecto[]) {
  const destinos = new Map<string, Pick<HistorialAgente, 'proyecto' | 'fase' | 'destino' | 'faseTerminada'>>();
  for (const t of tareas) t.objetivo.tareas.forEach((f, i) => {
    const destino = { proyecto: t.proyecto.nombre, fase: i + 1, destino: [t.proyecto.id, t.id, f.id] as const };
    for (const mision of f.historial_misiones ?? []) destinos.set(mision, destino);
    for (const uso of f.uso_intentos ?? []) destinos.set(uso.mision, destino);
    if (f.mision) destinos.set(f.mision, { ...destino, faseTerminada: f.estado === 'verificada' });
  });
  return destinos;
}

export function historialAgentes(filas: readonly FilaConsumo[], tareas: readonly TareaProyecto[],
  destinos = destinosHistorialAgentes(tareas)) {
  const historial = new Map<string, HistorialAgente[]>();
  for (const fila of filas) {
    if (fila.en_curso) continue;
    const porAgente = new Map<string, typeof fila.recibos>();
    for (const recibo of fila.recibos) {
      const id = aliasAgente(recibo.agent);
      if (!id) continue;
      const grupo = porAgente.get(id) ?? [];
      grupo.push(recibo);
      porAgente.set(id, grupo);
    }
    for (const [id, recibos] of porAgente) {
      const fecha = recibos.reduce((max, r) => Math.max(max, r.fecha_ms ?? 0), 0) || (fila.fecha ? fila.fecha * 1000 : undefined);
      const resultado = recibos.some(r => r.exit_code != null && r.exit_code !== 0) ? 'Con errores'
        : recibos.every(r => r.exit_code === 0) ? 'Terminó' : 'Registrada';
      const historialAgente = historial.get(id) ?? [];
      if (historialAgente.length === 5 && (fecha ?? 0) <= (historialAgente[4].fecha ?? 0)) continue;
      const modelo = recibos.reduce<typeof recibos[number] | undefined>((ultimo, r) =>
        r.modelo && (!ultimo || (r.fecha_ms ?? 0) >= (ultimo.fecha_ms ?? 0)) ? r : ultimo, undefined)?.modelo ?? undefined;
      historialAgente.push({ id: fila.run_id, fecha, resultado, modelo,
        ...destinos.get(fila.run_id), titulo: fila.objetivo_titulo ?? undefined, detalle: fila.fase ?? undefined });
      historialAgente.sort((a, b) => (b.fecha ?? 0) - (a.fecha ?? 0)).splice(5);
      historial.set(id, historialAgente);
    }
  }
  return historial;
}

export type HistorialAgente = {
  id: string; fecha?: number; resultado: string; modelo?: string; proyecto?: string; fase?: number; faseTerminada?: boolean;
  titulo?: string; detalle?: string; destino?: readonly [string, string, string];
};

export function textoCorrida(corrida: HistorialAgente, ahora: number) {
  const donde = corrida.fase != null && corrida.proyecto ? `fase ${corrida.fase} de ${corrida.proyecto}`
    : [corrida.detalle, corrida.titulo].filter(Boolean).join(' · ');
  const trabajo = corrida.resultado === 'Terminó' && corrida.faseTerminada && corrida.fase != null && corrida.proyecto
    ? `Terminó la ${donde}` : [corrida.resultado, donde].filter(Boolean).join(' · ');
  return [trabajo, corrida.fecha ? fechaRelativa(corrida.fecha, ahora) : undefined].filter(Boolean).join(' · ');
}

export function cuentaRegresivaCuota(restante: number | null, reinicio: number | null, ahora: number) {
  if (restante !== 0 || reinicio === null || reinicio <= ahora || !Number.isFinite(reinicio - ahora)) return;
  const segundos = Math.ceil((reinicio - ahora) / 1000);
  const dias = Math.floor(segundos / 86400);
  const reloj = [Math.floor(segundos / 3600) % 24, Math.floor(segundos / 60) % 60, segundos % 60]
    .map(n => String(n).padStart(2, '0')).join(':');
  return dias ? `${dias} d ${reloj}` : reloj;
}

export function iconoHistorial(resultado: string) {
  if (resultado === 'Cuota agotada') return 'reloj';
  if (resultado === 'Con errores') return 'alerta';
  return resultado === 'Terminó' ? 'hecho' : 'onda';
}

export function capacidadesAgente(a: EstadoAgente) {
  return [a.escribe && 'Implementar cambios', a.lee && 'Auditar resultados', a.planifica && 'Planificar tareas',
    a.sandbox && 'Trabajar en un entorno aislado', a.id === 'personalizado' && a.instalado && !a.sandbox && 'Usar la terminal interactiva']
    .filter(Boolean).join('\n') || 'Sin dato';
}

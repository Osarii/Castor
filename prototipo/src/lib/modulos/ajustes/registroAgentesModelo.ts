import type { EstadoAgente, LlaveAgente } from '$lib/servicios/registroAgentes';
import type { estadoAgente } from '$lib/shell/armazonModelo';
import type { CuentaCodex, ProveedorCuenta } from '$lib/servicios/cuentasCodex';

export const gruposAgentes = {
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
export type InstalacionAgente = { ruta: string; version: string | null };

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
    activo: false, motivo: 'Ejecutable ausente',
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
  if (!agente.planifica) return { activo: false };
  if (agente.estado_sesion === 'sesion_activa') return { activo: true, accion: 'probar' };
  if (agente.estado_sesion === 'sin_sesion') return { activo: false, motivo: 'Sesión sin iniciar', accion: 'sesion' };
  if (agente.id === 'gemini' && llaveroLeido && !llave) return { activo: false, motivo: 'Falta una llave de Google', accion: 'llave' };
  return { activo: false, motivo: agente.estado_sesion === 'error_de_ejecucion' ? 'Falló la comprobación de acceso' : 'Acceso sin comprobar', accion: 'comprobar' };
}

export function presentarAgente(agente: EstadoAgente, acceso: Acceso, actividad?: ReturnType<typeof estadoAgente>, actividadVerificada = true) {
  const grupo: GrupoAgentes = agente.api ? 'api' : !agente.instalado ? 'ausentes' : acceso.activo ? 'listos' : 'pendientes';
  const trabajando = actividad?.estado === 'Trabajando';
  const motivoMotor = actividad?.estado === 'Requiere atención' ? actividad.motivo : undefined;
  const motivo = trabajando ? undefined : motivoMotor ?? acceso.motivo ??
    (acceso.activo && !actividadVerificada ? 'Actividad sin comprobar' : undefined);
  const estado = trabajando ? 'Trabajando' : motivo || !acceso.activo ? 'Requiere atención' : 'En reposo';
  return { ...agente, ...acceso, grupo, estado, motivo,
    actividad: trabajando ? actividad.actividad : undefined, subtitulo: trabajando ? actividad.subtitulo : undefined,
    modelo: trabajando ? actividad.modelo : undefined };
}
export type FilaAgente = ReturnType<typeof presentarAgente>;

export function capacidadesAgente(a: EstadoAgente) {
  return [a.escribe && 'Implementar cambios', a.lee && 'Auditar resultados', a.planifica && 'Planificar tareas',
    a.sandbox && 'Trabajar en un entorno aislado', a.id === 'personalizado' && a.instalado && !a.sandbox && 'Usar la terminal interactiva']
    .filter(Boolean).join('\n') || 'Sin dato';
}

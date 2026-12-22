import type { PasoActividadRust } from '$lib/servicios/vistaFases';

/** Los datos desconocidos se omiten: nunca se usa el evento como texto de respaldo. */
export function textoPublicable(texto: string) {
  texto = texto.replace(/«(?:bun(?: --bun)? run [\w:.-]+(?: --host 127\.0\.0\.1 --port \d+ --strictPort)?|python3 -m uvicorn [\w.:]+ --host 127\.0\.0\.1 --port \d+)»/g, 'el comando de arranque');
  return !/(?:^|[\s"'])ts(?:[\s"':=]|$)|[{}]|\b(?:implementer|supervisor|auditor(?!í)|rtk|truncado|stdout|stderr|command_execution|item\.completed)\b|(?:fiber[/\\]|\.fiber-tmp)|\b(?:bun|npm|git|cargo|curl|sudo|bash|zsh|pnpm|yarn|node|python\d*|rg|cat|ls)\s+\S|\b[A-Z]+_[A-Z_]+\b/i.test(texto);
}

export function lenguajeLlano(texto: string, respaldo = 'No se pudo completar este paso. Vuelve a intentarlo.') {
  const humano = texto.replace(/\b(?:supervisor|implementer)\b/gi, 'agente').replace(/\b(?:El|el) auditor\b/g, 'La revisión');
  return textoPublicable(humano) ? humano : respaldo;
}

export function rutaPublicable(ruta: string) {
  return textoPublicable(ruta) && /^(?:[\p{L}\d_.@-]+\/)*[\p{L}\d_.@-]+$/u.test(ruta)
    && !ruta.split('/').includes('..') && !ruta.startsWith('/');
}

export function resumenPruebas(texto: string) {
  const limpio = texto.replace(/\x1b\[[0-9;]*m/g, '');
  const pasan = [...limpio.matchAll(/\b(\d+)\s+(?:pass(?:ed)?|pasaron)\b/gi)].at(-1)?.[1];
  const fallan = [...limpio.matchAll(/\b(\d+)\s+(?:fail(?:ed)?|fallaron)\b/gi)].at(-1)?.[1];
  return pasan !== undefined && fallan !== undefined ? `Corrió las pruebas: ${pasan} pasaron, ${fallan} fallaron` : '';
}

function contenido(texto: string, profundidad = 0): { salida: string; revisados?: number; completo?: boolean } {
  if (profundidad > 5) return { salida: '' };
  try {
    const dato = JSON.parse(texto);
    if (!dato || typeof dato !== 'object') return { salida: '' };
    if (/started|delta|progress/.test(dato.type ?? '') || ['in_progress', 'running'].includes(dato.status)) return { salida: '' };
    if (dato.type === 'agent_message') return { salida: '' };
    if (typeof dato.command === 'string' && !/\b(?:test|pytest|vitest|jest)\b/.test(dato.command)) return { salida: '' };
    const partes = ['item', 'message', 'result', 'output', 'aggregated_output', 'stdout', 'text', 'cuerpo']
      .flatMap(clave => typeof dato[clave] === 'string' ? [contenido(dato[clave], profundidad + 1)]
        : dato[clave] && typeof dato[clave] === 'object' ? [contenido(JSON.stringify(dato[clave]), profundidad + 1)] : []);
    return { salida: partes.map(p => p.salida).join('\n'),
      completo: dato.type === 'item.completed' || dato.status === 'completed' || partes.some(p => p.completo),
      revisados: Array.isArray(dato.reviewed_files) ? dato.reviewed_files.filter((r: unknown) => typeof r === 'string' && rutaPublicable(r)).length
        : partes.find(p => p.revisados !== undefined)?.revisados };
  } catch { return { salida: texto }; }
}

export function hechoDeActividad(paso: PasoActividadRust): string {
  // Los cambios de archivo ya están guardados aunque la invocación siga activa.
  if (['archivo', 'edicion', 'write', 'patch'].includes(paso.tipo) && paso.ruta && rutaPublicable(paso.ruta))
    return `${paso.fallo ? 'No pudo escribir' : 'Escribió'} ${paso.ruta}`;
  const dato = contenido(paso.cuerpo ?? '');
  // El proveedor envía resultados completos dentro de una invocación que sigue activa.
  if (paso.en_curso && !dato.completo) return '';
  if (['lectura', 'read'].includes(paso.tipo) && paso.ruta && rutaPublicable(paso.ruta)) return `Revisó ${paso.ruta}`;
  const pruebas = resumenPruebas(dato.salida);
  if (pruebas) return pruebas;
  if (dato.revisados) return `Revisó ${dato.revisados} archivos`;
  return '';
}

export class HechosActividad {
  private hechos = new Map<string, number>();
  agregar(pasos: readonly PasoActividadRust[]) {
    for (const paso of pasos) {
      const hecho = hechoDeActividad(paso);
      if (hecho) this.hechos.set(hecho, (this.hechos.get(hecho) ?? 0) + 1);
    }
  }
  resumen() {
    // Las comprobaciones permanecen visibles aunque haya muchos archivos cambiados.
    const prioridad = (texto: string) => texto.startsWith('Corrió las pruebas:') ? 0 : /^Revisó \d+ archivos$/.test(texto) ? 1 : 2;
    const hechos = [...this.hechos].sort(([a], [b]) => prioridad(a) - prioridad(b))
      .map(([texto, veces]) => texto + (veces > 1 ? ` (${veces} veces)` : ''));
    return { hechos: hechos.slice(0, 8), restantes: Math.max(0, hechos.length - 8) };
  }
}
